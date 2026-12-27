"""Soft and carved pieces of the bedroom, built with the tools of art/welt.
art/zimmer/build.py places them beside the furniture. Coordinates are those of
the game: x to the right, y up, z towards the player.
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "welt"))
from werkzeug import (
    F32,
    Ding,
    ball,
    blend,
    both,
    box,
    chain,
    crown,
    cut,
    drift,
    egg,
    egg_mesh,
    flecks,
    flower_shape,
    grass,
    axes,
    heart_field,
    join,
    leaf_shape,
    merge,
    paint,
    rod,
    sheet,
    spline,
    srgb,
    step,
    stitches,
    strew,
    tube,
    turned,
    unit,
    vec,
)

SIDES = (-1, 1)
TENT = vec(4.05, 0, -1.95)
DEN = -3.85
INK, CREAM, WHITE = srgb("382641"), srgb("ffe6bf"), srgb("fff8ee")
GOLD, PINK, ROSE = srgb("ffc553"), srgb("f66e9e"), srgb("e34e79")
BERRY, BLUSH, SHELL = srgb("c83368"), srgb("ffb5c8"), srgb("ffe1e3")
MINT, LILAC, SKY = srgb("a9e3cd"), srgb("b9a3ec"), srgb("9ad9ee")
ROUGH = {"holz": 0.6, "anstrich": 0.45, "lack": 0.25, "glasur": 0.2, "zauber": 0.3}
mats = {}


def mat(name):
    if name not in mats:
        mats[name] = paint(name, roughness=ROUGH.get(name.split()[0], 0.92))
    return mats[name]


def grid(rows, columns):
    return np.meshgrid(np.linspace(0, 1, rows), np.linspace(0, 1, columns), indexing="ij")


def wavy(a, b, t):
    return a + (b - a) * (0.5 - 0.5 * np.cos(np.pi * np.clip(t, 0, 1)))


def cloth(d, name, points, color, towards, thick=0.012, loose=None):
    """A sheet with two sides, or with one if it has no thickness. `towards` is a
    direction or one per point."""
    v, t, n = sheet(np.asarray(points, F32))
    way = np.broadcast_to(np.asarray(towards, F32), v.shape) if np.ndim(towards) == 1 else np.asarray(towards, F32).reshape(-1, 3)
    if (n * way).sum(1).mean() < 0:
        t, n = t[:, ::-1], -n
    color = np.asarray(color, F32)
    color = np.repeat(color[None], len(v), 0) if color.ndim == 1 else color.reshape(-1, 3)
    if not thick:
        d.put((v, t, n), mat(name), color, loose=loose)
        return v
    if loose is not None:
        loose = np.concatenate([np.ravel(loose)] * 2)
    d.put(merge([(v, t, n), (v - n * thick, t[:, ::-1], -n)]), mat(name), np.concatenate([color, color * 0.80]), loose=loose)
    return v


def folds(u, v, count, seed, sharp=0.75):
    """Hanging folds between -1 and 1 that shift and change over the height"""
    a = 2 * np.pi * (count * u + 0.13 * np.sin(v * 3.1 + seed) + 0.07 * np.sin(u * 9 + seed * 2.3)) + seed
    wave = np.sin(a)
    return np.sign(wave) * np.abs(wave) ** sharp * (0.72 + 0.28 * np.sin(u * 7.3 + seed * 1.7))


def shaded(color, fold, deep=0.52):
    """Dark in the depth of a fold, light on its ridge"""
    return np.asarray(color, F32) * (deep + (1.10 - deep) * (0.5 + 0.5 * fold))[..., None]


def pompom(d, at, r, color, name="plüsch"):
    d.put(egg_mesh(at, (r, r, r), 12, 8), mat(name), color)


def heart_patch(d, at, s, color, name="filz", turn=None, thick=0.20, sides=30):
    """A small padded heart. The rows of `turn` are its right, up and front."""
    a = np.arange(sides) * 2 * np.pi / sides
    x = np.sin(a) ** 3 * 0.5
    y = (13 * np.cos(a) - 5 * np.cos(2 * a) - 2 * np.cos(3 * a) - np.cos(4 * a)) * 0.03125 + 0.04
    patch(d, at, np.stack([x, y], 1) * s, thick * s, color, name, turn)


def star_reach(a, inner=0.52):
    """Outline of a five-pointed star with softened tips, one at angle zero"""
    k = np.pi / 5
    b = np.abs((np.asarray(a) + k) % (2 * k) - k)
    sharp = inner * np.sin(k) / (np.sin(b) + inner * np.sin(k - b))
    return 0.80 * sharp + 0.20 * (0.70 + 0.22 * np.cos(5 * np.asarray(a)))


def star_patch(d, at, r, color, name="filz", turn=None, thick=0.32, spin=0.0):
    a = np.arange(60) * 2 * np.pi / 60
    reach = star_reach(a)
    patch(d, at, np.stack([np.sin(a + spin), np.cos(a + spin)], 1) * reach[:, None] * r, thick * r, color, name, turn)


def patch(d, at, outline, thick, color, name, turn=None):
    rows = []
    for f in np.linspace(0, 1, 5):
        rows.append(np.concatenate([outline * (np.cos(f * np.pi / 2) ** 0.55 if f < 1 else 0), np.full((len(outline), 1), np.sin(f * np.pi / 2) ** 0.7 * thick)], 1))
    v, t, n = sheet(np.array(rows, F32), wrap=True)
    if n[:, 2].mean() < 0:
        t, n = t[:, ::-1], -n
    if turn is not None:
        v, n = v @ turn, n @ turn
    d.put(((v + vec(*at)).astype(F32), t, n.astype(F32)), mat(name), color)


# --- rug --------------------------------------------------------------------------

W, H = 4.64, 2.43


def night(x, z):
    """Colours of the woven night sky, and how far a motif stands out"""
    q = np.stack([x, 0 * x, z], 1)
    flow = np.sin(3.0 * (z + 0.42 * np.sin(x * 0.9 + 0.6)) + 1.9 * np.sin(x * 0.62 + z * 1.15) + 1.2 * drift(q, 0.9, 2.0))
    c = blend(np.repeat(srgb("17386a")[None], len(x), 0), srgb("255289"), 0.5 + 0.5 * flow)
    c = blend(c, srgb("3a6aa6"), 0.55 * step(0.86, 1.0, flow))
    raised = np.zeros(len(x), F32)

    def lay(color, mask):
        nonlocal c, raised
        c = blend(c, color, mask)
        raised = np.maximum(raised, mask)

    def disc(cx, cz, r, soft=0.035):
        return step(r + soft / 2, r - soft / 2, np.hypot(x - cx, z - cz))

    def star(cx, cz, r, turn, color):
        a = np.arctan2(x - cx, z - cz) + turn
        lay(color, step(1.08, 0.92, np.hypot(x - cx, z - cz) / (1.12 * r * star_reach(a))))

    # The moon lies in the corner beside the slide.
    moon = disc(-3.72, 1.33, 0.60) * (1 - disc(-3.47, 1.18, 0.52))
    lay(srgb("e8d3a0"), moon)
    for cx, cz, r, turn in [(-3.30, 1.02, 0.15, 0.2), (-0.62, 1.55, 0.19, 0.5), (1.05, -1.62, 0.15, 0.1), (2.55, 1.62, 0.17, 0.9), (3.95, 0.35, 0.20, 0.3), (-4.0, -0.62, 0.17, 0.7), (-0.75, -1.35, 0.13, 0.2), (3.35, -0.55, 0.12, 0.4)]:
        star(cx, cz, r, turn, srgb("d9b56c"))
    for cx, cz, r in [(-1.35, 0.95, 0.045), (-0.25, 0.72, 0.035), (0.35, 1.85, 0.045), (1.75, 1.25, 0.04), (3.1, 0.95, 0.045), (4.1, 1.6, 0.04), (-4.15, 0.35, 0.045), (-3.2, -0.15, 0.035), (2.3, -1.15, 0.045), (-3.65, -1.45, 0.04), (0.25, -0.9, 0.04), (3.7, -1.3, 0.04), (-1.4, -0.45, 0.04)]:
        lay(srgb("c9d8ec"), disc(cx, cz, r, 0.03))
    for cx, cz, s in [(3.55, 1.72, 1.0), (-1.75, 1.72, 0.72), (-3.75, -1.05, 0.72)]:
        puff = np.max([disc(cx + dx * s, cz + dz * s, r * s) for dx, dz, r in [(0, 0, 0.27), (-0.32, 0.07, 0.20), (0.33, 0.06, 0.22), (0.12, -0.13, 0.20), (-0.16, -0.08, 0.17)]], 0)
        puff = puff * step(cz + 0.21 * s, cz + 0.17 * s, z)
        lay(blend(np.repeat(srgb("8fa9d6")[None], len(x), 0), srgb("d8e2f3"), step(cz + 0.15 * s, cz - 0.25 * s, z)), puff)
    # A butterfly in the middle, as on Leonie's hat
    s = np.abs(x - 0.95)
    for a, reach, wide, cz, outer, inner in [(0.95, 0.80, 0.40, 0.02, "8f7fd0", "c79fdc"), (2.05, 0.58, 0.31, -0.02, "6f8fd2", "a3b8ea")]:
        gx, gz = np.sin(a), -np.cos(a)
        along, across = s * gx + (z - cz + 0.05) * gz, s * gz - (z - cz + 0.05) * gx
        r = np.hypot((along - reach * 0.56) / (reach * 0.56), across / (wide * (0.72 + 0.36 * along / reach)))
        lay(srgb(outer), step(1.03, 0.94, r))
        lay(srgb(inner), step(0.74, 0.66, r))
        lay(srgb("efe0c0"), step(0.27, 0.19, np.hypot((along - reach * 0.76) / reach, across / reach) * 2.1))
    lay(srgb("2a2350"), step(1.05, 0.9, np.hypot(s / 0.055, (z - 0.03) / 0.36)))
    edge = np.minimum(W - np.abs(x), H - np.abs(z))
    round_ = np.where(W - np.abs(x) < H - np.abs(z), z, x)
    lay(srgb("5f86bf"), step(0.155, 0.17, edge) * step(0.215, 0.20, edge))
    lay(srgb("d9c391"), step(0.265, 0.275, edge) * step(0.31, 0.30, edge))
    scallop = 0.335 + 0.075 * np.abs(np.sin(round_ * np.pi / 0.29))
    lay(srgb("5f86bf"), step(0.31, 0.32, edge) * step(scallop + 0.02, scallop, edge) * 0.75)
    return c, raised


def rug():
    d = Ding("Teppich", (0, 0, 1.25))
    rng = np.random.default_rng(5)

    def rounded(x, z, r=0.24):
        cx, cz = W - r, H - r
        dx, dz = np.abs(x) - cx, np.abs(z) - cz
        far = np.hypot(dx, dz)
        corner = (dx > 0) & (dz > 0) & (far > r)
        k = np.where(corner, r / np.maximum(far, 1e-6), 1)
        return np.where(corner, np.sign(x) * (cx + dx * k), x), np.where(corner, np.sign(z) * (cz + dz * k), z)

    v, u = grid(104, 196)
    x, z = rounded((u.ravel() * 2 - 1) * W, (v.ravel() * 2 - 1) * H)
    c, raised = night(x, z)
    edge = np.minimum(W - np.abs(x), H - np.abs(z))
    q = np.stack([x, 0 * x, z], 1)
    y = 0.004 + 0.026 * step(0.0, 0.07, edge) ** 0.5 + 0.008 * raised + 0.004 * drift(q, 7.0, 1.0)
    p = np.stack([x, y, z + 1.25], 1).astype(F32)
    v, t, n = sheet(p.reshape(104, 196, 3))
    if n[:, 1].mean() < 0:
        t, n = t[:, ::-1], -n
    d.put((v, t, n), mat("flor"), c * (0.80 + 0.10 * drift(q, 11, 4)[:, None]))
    m = 36000
    x, z = rounded(rng.uniform(-W, W, m), rng.uniform(-H, H, m))
    # More tufts along the rim, where the pile is seen from the side
    rim = rng.random(m) < 0.16
    side = rng.random(m) < W / (W + H)
    x = np.where(rim & ~side, np.sign(x) * (W - 0.02 * rng.random(m)), x)
    z = np.where(rim & side, np.sign(z) * (H - 0.02 * rng.random(m)), z)
    x, z = rounded(x, z)
    c, raised = night(x, z)
    p = np.stack([x, 0.016 + 0.008 * raised, z + 1.25], 1)
    grass(d, mat("flor"), p, rng.uniform(0.024, 0.040, m) * np.where(rim, 0.62, 1), c * rng.uniform(0.86, 1.22, (m, 1)), rng, 0.0128, 1.0, 0.86, 0.0, 0.74, 1.16)
    # Tassels on both short sides
    for s in SIDES:
        for i in range(36):
            at = -2.16 + i * 0.1234
            out = vec(s, 0, 0)
            path = np.stack([W + 0.17 * np.linspace(-0.1, 1, 6), 0.022 - 0.012 * np.linspace(0, 1, 6), at + 0.02 * np.sin(np.linspace(0, 3, 6) + i)], 1)
            path[:, 0] *= s
            d.put(tube((path + vec(0, 0, 1.25)).astype(F32), [0.012, 0.015, 0.012, 0.017, 0.020, 0.010], 6), mat("strick"), srgb("d9c391") * rng.uniform(0.85, 1.1))
            d.put(egg_mesh(path[2] + vec(0, 0, 1.25) + out * 0.004, (0.013, 0.017, 0.020), 8, 5), mat("strick"), srgb("5f86bf"))
    return d.done()


# --- wooden cat --------------------------------------------------------------------


def cat():
    home = vec(-1.10, 0.048, -1.51)
    d = Ding("Holzkatze", home)

    def split(p):
        q = p - home
        s = q.copy()
        s[:, 0] = np.abs(s[:, 0])
        return q, s

    def body(p):
        q, s = split(p)
        f = egg(q, (0, 0.47, -0.01), (0.215, 0.49, 0.185))
        f = join(f, egg(s, (0.10, 0.22, -0.03), (0.175, 0.23, 0.21)), 0.10)
        f = join(f, rod(s, (0.085, 0.56, 0.09), (0.112, 0.10, 0.145), 0.072, 0.080), 0.035)
        f = join(f, egg(s, (0.125, 0.065, 0.185), (0.098, 0.080, 0.125)), 0.02)
        toes = np.minimum(rod(s, (0.092, 0.02, 0.32), (0.094, 0.11, 0.30), 0.011), rod(s, (0.156, 0.02, 0.32), (0.154, 0.11, 0.30), 0.011))
        return both(cut(f, toes, 0.012), -q[:, 1], 0.02)

    def head(p):
        q, s = split(p)
        f = egg(q, (0, 1.13, 0), (0.285, 0.240, 0.222))
        f = join(f, egg(s, (0.150, 1.055, 0.05), (0.145, 0.115, 0.145)), 0.06)
        flat = s * vec(1, 1, 1.75)
        ear = join(rod(flat, (0.160, 1.27, -0.01), (0.236, 1.565, -0.01), 0.112, 0.020), egg(s, (0.16, 1.27, 0), (0.12, 0.08, 0.09)), 0.03)
        hollow = rod(flat, (0.166, 1.30, 0.115), (0.228, 1.50, 0.075), 0.062, 0.014)
        f = join(f, cut(ear * 0.7, hollow * 0.7, 0.015), 0.035)
        f = join(f, egg(s, (0.060, 1.058, 0.205), (0.080, 0.060, 0.056)), 0.014)
        return f

    def coat(p, n):
        q, s = split(p)
        c = np.repeat(srgb("bd7140")[None], len(p), 0)
        c = blend(c, srgb("a45a30"), 0.6 * step(0.55, 0.1, q[:, 1]) * step(0.1, -0.3, n[:, 2]))
        belly = np.hypot(q[:, 0] / 0.150, (q[:, 1] - 0.44) / 0.37)
        c = blend(c, srgb("f2c98e"), step(1.02, 0.94, belly) * step(0.05, 0.25, n[:, 2]))
        for y in (0.40, 0.55, 0.70):
            band = np.abs(q[:, 1] - y - 0.05 * s[:, 0]) / 0.022
            c = blend(c, srgb("6b3a2c"), step(1.2, 0.8, band) * step(0.135, 0.165, s[:, 0]))
        return blend(c, srgb("7d3c28"), step(0.155, 0.135, q[:, 1]) * step(0.0, 0.06, q[:, 2]))

    def face(p, n):
        q, s = split(p)
        c = np.repeat(srgb("cd8147")[None], len(p), 0)
        front = step(-0.1, 0.25, n[:, 2])
        c = blend(c, srgb("efc288"), step(1.05, 0.9, np.hypot(q[:, 0] / 0.055, (q[:, 1] - 1.19) / 0.16)) * front)
        patch_ = np.hypot((s[:, 0] - 0.116) / 0.098, (q[:, 1] - 1.165 - 0.25 * (s[:, 0] - 0.11)) / 0.098)
        c = blend(c, srgb("44303a"), step(1.04, 0.95, patch_) * front)
        for x in (0.0, 0.062):
            c = blend(c, srgb("6b3a2c"), step(1.1, 0.85, np.hypot((s[:, 0] - x) / 0.015, (q[:, 1] - 1.345) / 0.075)))
        c = blend(c, srgb("fbe5c2"), step(1.06, 0.96, np.hypot((s[:, 0] - 0.060) / 0.083, (q[:, 1] - 1.053) / 0.062)) * step(0.16, 0.20, q[:, 2]))
        ear = step(1.345, 1.375, q[:, 1] - 0.10 * (s[:, 0] - 0.16))
        c = blend(c, srgb("44303a"), ear)
        inner = step(0.062, 0.045, np.abs(s[:, 0] - 0.166 - 0.31 * (q[:, 1] - 1.30))) * step(0.012, 0.03, q[:, 2] + 0.03) * step(1.30, 1.36, q[:, 1]) * step(1.50, 1.46, q[:, 1]) * step(0.2, 0.5, n[:, 2])
        return blend(c, srgb("f0a08e"), inner)

    whole = lambda p: np.minimum(body(p), head(p))
    lo, hi = home + vec(-0.36, -0.03, -0.30), home + vec(0.36, 1.66, 0.36)
    d.sculpt(body, (lo, vec(hi[0], 1.02, hi[2])), 0.011, 15000, mat("holz"), coat, whole, 0.12, 0.7)
    d.sculpt(head, (vec(lo[0], 0.86, lo[2]), hi), 0.0095, 17000, mat("holz"), face, whole, 0.09, 0.6)

    def scarf(p):
        q, _ = split(p)
        t = np.hypot(q[:, 0] / 1.08, q[:, 2] - 0.005)
        a = np.arctan2(q[:, 0], q[:, 2])
        y = q[:, 1] - 0.905 - 0.018 * np.cos(a)
        return np.hypot(t - 0.165, y * 1.05) - 0.070 - 0.007 * np.sin(y * 85 + 0.7 * np.sin(a * 3))

    def tails(p):
        q, _ = split(p)
        a = box((q - vec(0.115, 0.735, 0.205)) @ turned(-0.10, 0.25, 0.16).T, (0, 0, 0), (0.052, 0.140, 0.019), 0.017)
        b = box((q - vec(0.055, 0.775, 0.222)) @ turned(-0.10, 0.1, -0.12).T, (0, 0, 0), (0.048, 0.100, 0.018), 0.016)
        return join(np.minimum(a, b), egg(q, (0.088, 0.885, 0.215), (0.056, 0.052, 0.040)), 0.012)

    red = lambda v, n: blend(np.repeat(srgb("cf3350")[None], len(v), 0), srgb("ffd9c9"), step(0.2, 0.5, np.sin((v[:, 1] - home[1]) * 62)) * step(home[1] + 0.80, home[1] + 0.78, v[:, 1]))
    d.sculpt(scarf, (home + vec(-0.30, 0.78, -0.28), home + vec(0.30, 1.04, 0.30)), 0.010, 6500, mat("strick"), red, whole)
    d.sculpt(tails, (home + vec(-0.05, 0.55, 0.10), home + vec(0.24, 0.98, 0.30)), 0.008, 2600, mat("strick"), red, whole)
    d.sculpt(lambda p: heart_field(p, home + vec(-0.075, 0.795, 0.245), 0.105, 0.030), (home + vec(-0.16, 0.71, 0.19), home + vec(0.01, 0.88, 0.30)), 0.006, 900, mat("glasur"), GOLD, strength=0.3)
    d.put(egg_mesh(home + vec(0, 1.092, 0.263), (0.036, 0.026, 0.020), 16, 9), mat("lack"), INK)
    d.put(egg_mesh(home + vec(-0.012, 1.101, 0.280), (0.010, 0.006, 0.004), 8, 5), mat("lack"), WHITE)
    for s in SIDES:
        mouth = spline([(0, 1.068, 0.268), (s * 0.018, 1.040, 0.266), (s * 0.052, 1.030, 0.260), (s * 0.088, 1.048, 0.246)], 12)
        d.put(tube(mouth + home, 0.0052, 6), mat("lack"), INK)
        for i in range(3):
            y = 1.075 - 0.024 * i
            line = spline([(s * 0.095, y, 0.238), (s * 0.20, y + 0.022 - 0.022 * i, 0.262), (s * 0.31, y + 0.018 - 0.040 * i, 0.215)], 12)
            d.put(tube(line + home, np.linspace(0.0052, 0.0018, 12), 5), mat("lack"), srgb("fff1da"))
    objects = [d.done()]

    for s, side in ((-1, "L"), (1, "R")):
        at = home + vec(s * 0.107, 1.16, 0.238)
        d = Ding(f"Auge.{side}", at)
        d.put(egg_mesh(at - vec(0, 0, 0.014), (0.054, 0.056, 0.034), 24, 13), mat("glasur"), srgb("fffaf0"))
        d.put(egg_mesh(at + vec(0, -0.002, 0.004), (0.041, 0.044, 0.024), 22, 11), mat("glasur"), srgb("2f7fb8"))
        d.put(egg_mesh(at + vec(0, -0.008, 0.009), (0.030, 0.032, 0.0215), 20, 10), mat("glasur"), srgb("7fd6f0"))
        d.put(egg_mesh(at + vec(0, 0, 0.012), (0.017, 0.031, 0.0225), 18, 10), mat("lack"), INK)
        d.put(egg_mesh(at + vec(-0.014, 0.018, 0.031), (0.011, 0.012, 0.005), 10, 6), mat("glasur"), WHITE)
        d.put(egg_mesh(at + vec(0.014, -0.016, 0.029), (0.005, 0.006, 0.004), 8, 5), mat("glasur"), WHITE)
        objects.append(d.done())

    mid = home + vec(0.31, 0.37, -0.09)
    d = Ding("Schwanz", mid)
    line = spline([(0.0, -0.30, 0), (0.03, -0.16, 0), (0.02, 0.0, 0), (-0.03, 0.14, 0), (-0.02, 0.26, 0), (0.06, 0.33, 0)], 40) + mid
    u = np.linspace(0, 1, 40)
    r = 0.052 + 0.016 * np.sin(np.pi * u) - 0.024 * step(0.88, 1.0, u)
    v, t, n = tube(line, r, 18)
    ring = np.concatenate([np.repeat(u, 18), [0, 1]])
    c = blend(np.repeat(srgb("bd7140")[None], len(v), 0), srgb("6b3a2c"), np.maximum(step(0.80, 0.83, ring), step(0.35, 0.7, np.sin(ring * 26)) * step(0.80, 0.76, ring)))
    d.put((v, t, n), mat("holz"), c)
    d.put(egg_mesh(line[-1], (0.030, 0.030, 0.030), 14, 8), mat("holz"), srgb("6b3a2c"))
    objects.append(d.done())
    return objects


# --- bed --------------------------------------------------------------------------


def quilt():
    """A patchwork cover. It turns around the mattress when Leonie jumps."""
    d = Ding("Bettdecke", (DEN, 1.79, -3))
    nx, nz = 10, 5
    x0, x1, z0, z1 = DEN - 2.15, DEN + 2.15, -4.06, -1.93
    v, u = grid(nz * 18 + 1, nx * 18 + 1)
    a, b = u * nx, v * nz
    i, k = np.minimum(a.astype(int), nx - 1), np.minimum(b.astype(int), nz - 1)
    fa, fb = a - i, b - k
    puff = (np.clip(4 * fa * (1 - fa), 0, 1) * np.clip(4 * fb * (1 - fb), 0, 1)) ** 0.42
    x, z = x0 + (x1 - x0) * u, z0 + (z1 - z0) * v
    q = np.stack([x, 0 * x, z], -1).reshape(-1, 3)
    crinkle = (np.sin(a * 23 + 3 * np.sin(b * 5)) * np.sin(b * 21 + 2 * np.sin(a * 7))) * (1 - puff)
    y = 1.846 + 0.036 * puff + 0.0035 * crinkle + 0.005 * drift(q, 4, 1).reshape(u.shape) * puff
    base = np.array([srgb(c) for c in ("ffc2d2", "fff3e2", "f893b2", "d9c7f4", "ffdfe4", "bfe8d8")], F32)
    kind = (i * 5 + k * 7 + (i * k) % 4) % 6
    c = base[kind]
    motif = (i * 3 + k * 5) % 5
    dots = step(0.030, 0.018, np.hypot((fa * 4 + 0.5) % 1 - 0.5, (fb * 4 + 0.5) % 1 - 0.5) * 0.10)
    lines = step(0.25, 0.32, np.abs((fa * 5) % 1 - 0.5))
    heart = np.hypot((fa - 0.5) * 2.6, ((fb - 0.46) * -2.6) + 0.62 * np.sqrt(np.abs(fa - 0.5) * 2.6) - 0.1)
    print_ = np.where(motif == 0, dots, np.where(motif == 1, lines * 0.6, np.where(motif == 2, step(0.78, 0.66, heart), 0)))
    tone = np.where((kind == 1)[..., None] | (kind == 4)[..., None], srgb("f47fa6"), srgb("fff6ec"))
    c = c * (1 - print_[..., None]) + tone * print_[..., None]
    c = c * (0.62 + 0.42 * puff[..., None] ** 0.8)
    cloth(d, "decke", np.stack([x, y, z], -1), c, (0, 1, 0), 0)
    for j in range(1, nx):
        at = x0 + (x1 - x0) * j / nx
        for off in (-0.02, 0.02):
            d.put(stitches(vec(at + off, 1.8545, z0) + np.linspace(0, 1, 30)[:, None] * vec(0, 0, z1 - z0), 0.030, 0.022, 0.0028), mat("filz"), WHITE)
    for j in range(1, nz):
        at = z0 + (z1 - z0) * j / nz
        d.put(stitches(vec(x0, 1.8545, at + 0.02) + np.linspace(0, 1, 30)[:, None] * vec(x1 - x0, 0, 0), 0.030, 0.022, 0.0028), mat("filz"), WHITE)
    return d.done()


def pillow(name, x, printed):
    """An oval cushion with an opening in the middle"""
    d = Ding(name, (x, 1.94, -3.77))

    def point(a, t, lift=0.0):
        c, s = np.cos(a), np.sin(a)
        corner = 1 + 0.09 * np.sin(2 * a) ** 2 + 0.035 * np.sin(5 * a)
        rho = (1 + np.cos(t)) / 2
        near = np.abs(np.cos(t)) ** 3
        gather = 0.010 * near * np.sin(a * 23 + 2 * np.sin(a * 5))
        r1 = 0.107 + (0.31 * corner) * rho + gather
        r2 = 0.068 + (0.256 * corner) * rho + gather
        y = (0.111 + lift) * np.sin(t) * (1 + 0.05 * np.sin(3 * a + 1))
        return np.stack([x + c * r1, 1.94 + y, -3.77 + s * r2], -1).astype(F32)

    t, a = np.meshgrid(np.linspace(-np.pi / 2, 1.5 * np.pi, 41), np.linspace(0, 2 * np.pi, 121)[:-1], indexing="ij")
    p = point(a, t)
    v, f, n = sheet(p, wrap=True)
    middle = np.stack([x + np.cos(a) * 0.262, 0 * a + 1.94, -3.77 + np.sin(a) * 0.196], -1).reshape(-1, 3)
    if (n * (v - middle)).sum() < 0:
        f, n = f[:, ::-1], -n
    c = np.repeat((srgb("fff0dc") if printed else srgb("fffaf5"))[None], len(v), 0)
    near = np.abs(np.cos(t)).ravel() ** 4
    c = c * (1 - 0.30 * near * (0.6 + 0.4 * np.sin(a.ravel() * 23 + 2 * np.sin(a.ravel() * 5))))[:, None]
    d.put((v, f, n), mat("leinen" if printed else "plüsch"), c)
    ring = np.linspace(0, 2 * np.pi, 90)
    for t0 in (0, np.pi):
        d.put(tube(point(ring, np.full(90, t0)), 0.0105, 8), mat("filz"), srgb("e99a86") if printed else SKY)
    if printed:
        shape, shade_, mask = flower_shape(5, 0.15, 0.42, 2, 0.05, 1, (-1, 0, 1), (7, 4))
        rng = np.random.default_rng(4)
        for i in range(26):
            a0, t0 = i * 2.399, np.pi / 2 + rng.uniform(-0.95, 0.95)
            at = point(np.array([a0]), np.array([t0]))
            e = 0.01
            n = unit(np.cross(point(np.array([a0 + e]), np.array([t0])) - at, point(np.array([a0]), np.array([t0 + e])) - at))
            n = n * np.sign(n[:, 1:2])
            strew(d, shape, mat("filz"), [srgb("ee8f86"), srgb("7fbfb4"), srgb("e9b35f")][i % 3], at, axes(n, np.array([a0 * 3])), rng.uniform(0.026, 0.042), shade_, mask)
    else:
        for i in range(12):
            at = point(np.array([i * 2.399]), np.array([np.pi / 2 + 0.8 * np.sin(i * 5.1)]), 0.002)[0]
            for dx, r in [(-0.018, 0.013), (0, 0.018), (0.018, 0.014)]:
                d.put(egg_mesh(at + vec(dx, 0, 0), (r, 0.006, r), 10, 6), mat("filz"), srgb("a9d9ef"))
    return d.done()


# --- den and tent ---------------------------------------------------------------------


def drape(d, name, color, left, right, out, count, deep, seed, trim=None, rows=30, columns=73, top=0.0, loose=None):
    """Folded cloth between two curves given as (height, x, z) from top to bottom."""
    v, u = grid(rows, columns)
    left, right = np.asarray(left, F32), np.asarray(right, F32)
    s = np.linspace(0, 1, len(left))

    def curve(p):
        fine = spline([(a, b, c) for a, b, c in zip(p[:, 1], p[:, 0], p[:, 2])], rows)
        return fine

    a, b = curve(left), curve(right)
    base = a[:, None] * (1 - u[..., None]) + b[:, None] * u[..., None]
    wide = np.linalg.norm(b - a, axis=1)
    fold = folds(u, v, count, seed)
    out = np.asarray(out, F32)
    depth = deep * (0.65 + 0.35 * wide / wide.max())[:, None] * (1 - top * step(0.10, 0.0, v))
    p = base + (out if out.ndim == 1 else out)[...] * (fold * depth)[..., None]
    cloth(d, name, p, shaded(color, fold), out if out.ndim == 1 else out.reshape(-1, 3), 0.010, loose)
    if trim is not None:
        for k in (0, columns - 1):
            d.put(tube(p[:, k], 0.013, 7), mat("filz"), trim)
        d.put(tube(p[-1], 0.012, 7), mat("filz"), trim)
    return p


def den_curtains():
    d = Ding("Vorhaenge")
    front = vec(0, 0, 1)
    for s in SIDES:
        xc = DEN + s * 1.495
        # Velvet with a square window. The cells inside of it are left out.
        v, u = grid(40, 91)
        x, y = xc - 0.735 + 1.47 * u, 1.53 - 1.49 * v
        frame = np.maximum(np.abs(x - xc), np.abs(y - 0.87))
        calm = step(0.29, 0.44, frame)
        fold = folds(u, v, 9, 1.3 + s) * calm
        z = -1.895 + 0.030 * fold
        points = np.stack([x, y, z], -1).astype(F32)
        vv, tt, nn = sheet(points)
        middle = points.reshape(-1, 3)[tt].mean(1)
        tt = tt[np.maximum(np.abs(middle[:, 0] - xc), np.abs(middle[:, 1] - 0.87)) > 0.275]
        if nn[:, 2].mean() < 0:
            tt, nn = tt[:, ::-1], -nn
        c = shaded(BERRY, fold).reshape(-1, 3)
        d.put((vv, tt, nn), mat("samt"), c)
        square = [(xc - 0.29, 0.58), (xc + 0.29, 0.58), (xc + 0.29, 1.16), (xc - 0.29, 1.16)]
        for i in range(4):
            a, b = square[i], square[(i + 1) % 4]
            d.put(tube(np.linspace((*a, -1.862), (*b, -1.862), 12).astype(F32), 0.026, 10), mat("filz"), SHELL)
            d.put(egg_mesh((*a, -1.856), (0.040, 0.040, 0.034), 14, 8), mat("filz"), BLUSH)
        # A small box of felt flowers below the window
        d.sculpt(lambda p: box(p, (xc, 0.515, -1.825), (0.27, 0.048, 0.045), 0.02), (vec(xc - 0.33, 0.42, -1.91), vec(xc + 0.33, 0.60, -1.74)), 0.012, 700, mat("holz"), srgb("e9b47c"))
        shape, shade_, mask = flower_shape(6, 0.3, 0.42, 2, 0.05)
        m = 7
        at = np.stack([xc - 0.225 + 0.075 * np.arange(m), 0.592 + 0.016 * np.sin(np.arange(m) * 2.4), np.full(m, -1.80)], 1)
        tint = np.array([[PINK, GOLD, LILAC, SKY][(i + (s > 0)) % 4] for i in range(m)])
        strew(d, shape, mat("filz"), tint, at, axes(np.repeat(vec(0, 0.55, 1)[None], m, 0), np.arange(m) * 1.0), 0.050, shade_, mask)
        # Drapes, tied back with a golden heart
        ys = [1.52, 1.20, 0.94, 0.73, 0.50, 0.24, 0.06]
        inner = [0.36, 0.50, 0.70, 0.835, 0.79, 0.70, 0.66]
        outer = [0.93, 0.96, 0.98, 0.955, 1.02, 1.08, 1.10]
        edge = lambda xs: [(y, DEN + s * q, -1.795) for y, q in zip(ys, xs)]
        drape(d, "samt", srgb("ee5b8e"), edge(inner), edge(outer), front, 6, 0.040, 0.7 + s, trim=srgb("ffd98a"))
        d.put(tube(spline([(DEN + s * 0.815, 0.715, -1.79), (DEN + s * 0.835, 0.72, -1.735), (DEN + s * 0.90, 0.735, -1.715), (DEN + s * 0.96, 0.75, -1.74), (DEN + s * 0.98, 0.755, -1.80)], 20), 0.022, 9, flat=0.5), mat("filz"), srgb("ffd98a"))
        heart_patch(d, (DEN + s * 0.895, 0.735, -1.700), 0.115, GOLD, "glasur")
    # A scalloped valance with little bobbles across the entrance
    v, u = grid(12, 160)
    x = DEN + (u * 2 - 1) * 1.06
    wave = np.abs(np.sin(u * np.pi * 9))
    y = 1.555 - v * (0.085 + 0.075 * wave)
    z = -1.755 + 0.010 * np.sin(u * 60) * v
    stripe = (np.floor(u * 9) % 2)[..., None]
    p = np.stack([x, y, z], -1)
    cloth(d, "samt", p, (srgb("ffc3d3") * stripe + srgb("d63b72") * (1 - stripe)) * (0.78 + 0.25 * v[..., None]), front, 0.010)
    d.put(tube(p[-1].astype(F32), 0.0095, 6), mat("filz"), srgb("ffd98a"))
    for i in range(10):
        pompom(d, (DEN - 1.06 + 2.12 * i / 9, 1.455, -1.745), 0.030, [srgb("ffd98a"), WHITE][i % 2])
    return d.done()


def around_tent(a, h, r):
    a, h, r = np.broadcast_arrays(np.asarray(a, F32), np.asarray(h, F32), np.asarray(r, F32))
    return np.stack([TENT[0] + r * np.sin(a), h, TENT[2] + r * np.cos(a)], -1).astype(F32)


def outward(a):
    """Right, up and front of something that sits on the wall of the tent"""
    return np.array([[np.cos(a), 0, -np.sin(a)], [0, 1, 0], [np.sin(a), 0, np.cos(a)]], F32)


STEP = 2 * np.pi / 20
BANDS = [
    (0.0, 0.33, "d8406f"),
    (0.33, 0.39, "ffe1e3"),
    (0.39, 0.55, "f0648f"),
    (0.55, 1.27, "ffcbd9"),
    (1.27, 1.32, "e34e79"),
    (1.32, 1.66, "ffb0c5"),
    (1.66, 1.69, "e34e79"),
    (1.69, 1.97, "fff0ec"),
]


def tent_wall(name, first, last):
    d = Ding(name)
    a0, a1 = (first - 0.5) * STEP, (last + 0.5) * STEP
    count = last - first + 1
    a = np.linspace(a0, a1, count * 16 + 1)
    heights, tones = [], []
    for low, high, code in BANDS:
        ys = np.linspace(low, high, max(2, int((high - low) / 0.06)))
        heights += list(ys)
        tones += [srgb(code)] * len(ys)
    h = np.array(heights, F32)[:, None]
    fold = np.sin(a * 60 + 0.5 * np.sin(a * 7))[None] * (0.75 + 0.25 * np.cos(h * 1.3))
    r = 1.668 + 0.017 * fold
    p = around_tent(a[None], h, r)
    c = shaded(np.array(tones)[:, None], fold, 0.70)
    c = c * (0.80 + 0.20 * step(0.0, 0.25, h))[..., None]
    out = np.broadcast_to(np.stack([np.sin(a), 0 * a, np.cos(a)], -1)[None], p.shape)
    cloth(d, "zelt", p, c, out, 0.014)
    for y, tint in [(0.36, ROSE), (1.295, SHELL), (1.675, SHELL)]:
        for side in SIDES:
            line = around_tent(a, y, 1.668 + side * 0.022 + 0.017 * np.sin(a * 60 + 0.5 * np.sin(a * 7)))
            d.put(stitches(line, 0.034, 0.024, 0.0042), mat("filz"), tint)
    d.put(tube(around_tent(a, 1.965, 1.668), 0.020, 8), mat("filz"), srgb("f0648f"))
    for i in range(first, last + 1):
        for side in SIDES:
            # Nobody looks behind the tent.
            if side > 0 and 7 <= i <= 13:
                continue
            sit = lambda t, y, lift=0.0: around_tent(t, y, 1.664 + side * (0.021 + lift) + 0.017 * np.sin(t * 60 + 0.5 * np.sin(t * 7)))
            for j in range(5):
                for k in range(3):
                    t = i * STEP + (k - 1 + 0.5 * (j % 2) - 0.25) * STEP / 3
                    turn = outward(t) * vec(side, 1, side)[:, None]
                    if (i + j + k) % 5 == 0:
                        heart_patch(d, sit(t, 0.64 + j * 0.132), 0.068, ROSE, turn=turn, sides=12)
                    else:
                        d.put(egg_mesh(sit(t, 0.64 + j * 0.132), (0.017, 0.017, 0.017), 7, 5), mat("filz"), [WHITE, PINK][(j + k) % 2])
            # Golden crowns with pearls
            t = i * STEP
            turn = outward(t) * vec(side, 1, side)[:, None]
            shape = np.array([(-0.098, -0.062), (0, -0.072), (0.098, -0.062), (0.122, 0.064), (0.060, 0.012), (0, 0.105), (-0.060, 0.012), (-0.122, 0.064)], F32)
            closed = np.concatenate([shape, shape[:1]])
            outline = np.concatenate([np.linspace(closed[k], closed[k + 1], 5)[:-1] for k in range(8)])
            patch(d, sit(t, 1.480), outline, 0.020, srgb("ffc94f"), "filz", turn)
            for dx, dy in [(-0.122, 0.072), (0, 0.113), (0.122, 0.072)]:
                d.put(egg_mesh(sit(t, 1.480, 0.010) + vec(dx, dy, 0) @ turn, (0.017, 0.017, 0.017), 9, 6), mat("lack"), WHITE)
    return d.done()


def tent_floor():
    """A round carpet like a big blossom. The centre of its bounds is pinned."""
    d = Ding("Schloss")
    rad, a = np.meshgrid(np.linspace(0, 1, 26), np.linspace(0, 2 * np.pi, 161), indexing="ij")
    petal = np.abs(np.sin(a * 6))
    h = 0.045 + 0.014 * step(0, 0.5, petal) * step(0.1, 0.4, rad) * step(1.0, 0.9, rad)
    p = around_tent(a, h, rad * 1.735)
    c = blend(np.repeat(srgb("c8386a")[None], a.size, 0), srgb("ec7ba0"), (step(0.0, 0.35, petal) * step(0.70 + 0.16 * petal, 0.62 + 0.16 * petal, rad)).ravel())
    c = blend(c, srgb("ffc3d0"), step(0.30, 0.27, rad).ravel())
    cloth(d, "flor", p, c, (0, 1, 0), 0.004)
    ring = np.linspace(0, 2 * np.pi, 145)
    d.put(tube(around_tent(ring, 0.030, 1.730), 0.030, 10), mat("filz"), srgb("ffb5c8"))
    return d.done()


def tent_roof():
    d = Ding("Zeltdach")
    v, u = grid(26, 20 * 12 + 1)
    a = (u * 20 - 0.5) * STEP
    part = (u * 20) % 1
    sag = np.sin(np.pi * part) ** 0.8
    r = 1.845 * (1 - v) + 0.045 * v - 0.13 * np.sin(np.pi * v) * (1 - 0.4 * v) - 0.050 * sag * (1 - v) * step(0.0, 0.15, v)
    h = 1.940 + 1.36 * v - 0.030 * sag * np.sin(np.pi * v)
    p = around_tent(a, h, r)
    which = np.minimum((u * 20).astype(int), 19) % 2
    c = np.where(which[..., None] == 1, srgb("f2709d"), srgb("ffa3ba"))
    c = c * (0.80 + 0.24 * sag[..., None] ** 0.6) * (0.86 + 0.16 * v[..., None])
    n = np.stack([np.sin(a), 0 * a + 1.0, np.cos(a)], -1)
    cloth(d, "zelt", p, c, n, 0.016)
    for i in range(20):
        k = i * 12
        line = p[:, k] + n[0, k] * 0.004
        d.put(tube(line.astype(F32), np.linspace(0.017, 0.010, len(line)), 8), mat("filz"), SHELL)
        mid = i * STEP
        for row, size in [(6, 0.17), (14, 0.105)]:
            spot = p[row, k + 6]
            up = unit(p[row + 1, k + 6] - p[row - 1, k + 6])
            right = np.array([np.cos(mid), 0, -np.sin(mid)], F32)
            turn = np.stack([right, up, np.cross(right, up)])
            if (i + (row > 6)) % 2 == 0:
                heart_patch(d, spot + turn[2] * 0.004, size, srgb("fff0df") if row == 6 else GOLD, turn=turn)
            elif row == 6:
                star_patch(d, spot + turn[2] * 0.004, 0.085, srgb("ffd56a"), turn=turn)
    # Valance of rounded flaps, a golden cord and bobbles
    v, u = grid(9, 20 * 14 + 1)
    part = (u * 20) % 1
    a = (u * 20 - 0.5) * STEP
    drop = 0.095 + 0.115 * np.sin(np.pi * part) ** 0.7
    flare = 1.850 + 0.028 * v + 0.012 * np.sin(np.pi * part) * v
    p = around_tent(a, 1.965 - drop * v, flare)
    which = np.minimum((u * 20).astype(int), 19) % 2
    c = np.where(which[..., None] == 1, srgb("fff0ec"), srgb("e9557f")) * (0.92 + 0.10 * v[..., None])
    out = np.stack([np.sin(a), 0 * a, np.cos(a)], -1)
    cloth(d, "zelt", p, c, out, 0.012)
    d.put(tube(p[-1], 0.011, 6), mat("filz"), srgb("ffd06a"))
    d.put(tube(around_tent(a[0], 1.962, 1.862), 0.019, 8), mat("filz"), srgb("ffd06a"))
    for i in range(20):
        at = around_tent((i - 0.5) * STEP, 1.835, 1.880)
        pompom(d, at, 0.036, [srgb("ffd06a"), srgb("fff4e8")][i % 2])
    # Entrance: posts and drapes with little clouds that hold them back
    for s in SIDES:
        a0 = s * np.pi / 4
        d.put(tube(np.linspace(around_tent(a0, 0.04, 1.67), around_tent(a0, 1.92, 1.67), 14).astype(F32), 0.045, 14), mat("anstrich"), srgb("a9d36a"))
        ys = [1.93, 1.62, 1.28, 1.02, 0.87, 0.62, 0.32, 0.06]
        inner = [-0.05, -0.02, 0.05, 0.12, 0.145, 0.11, 0.05, 0.02]
        outer = [0.33, 0.325, 0.31, 0.275, 0.255, 0.29, 0.345, 0.37]
        v, u = grid(44, 84)
        t = np.linspace(0, 1, 60)
        steps = spline([(y, i_, o) for y, i_, o in zip(ys, inner, outer)], 44)
        off = steps[:, 1:2] * (1 - u) + steps[:, 2:3] * u
        fold = folds(u, v, 5, 0.4 + s, 0.8)
        angle = a0 + s * off
        p = around_tent(angle, steps[:, :1] + 0 * u, 1.735 + 0.034 * fold)
        out = np.stack([np.sin(angle), 0 * angle, np.cos(angle)], -1)
        stripe = step(0.80, 0.90, np.abs(u * 2 - 1))[..., None]
        cloth(d, "samt", p, shaded(srgb("ea4f83") * (1 - stripe) + srgb("ffd3dd") * stripe, fold), out, 0.012)
        mid = a0 + s * 0.20
        turn = outward(mid)
        for dx, dy, q in [(0, 0, 0.082), (-0.10, -0.015, 0.062), (0.10, -0.015, 0.064), (-0.04, 0.045, 0.058), (0.05, 0.042, 0.052), (0.165, -0.03, 0.040), (-0.165, -0.03, 0.040)]:
            d.put(egg_mesh(around_tent(mid, 0.87, 1.80) + vec(dx, dy, 0) @ turn, (q, q * 0.82, q), 16, 10), mat("plüsch"), WHITE)
        star_patch(d, around_tent(mid, 0.87, 1.875), 0.055, GOLD, "glasur", turn)
    d.put(egg_mesh(TENT + vec(0, 3.32, 0), (0.115, 0.115, 0.115), 24, 14), mat("glasur"), srgb("ffc53f"))
    d.put(egg_mesh(TENT + vec(0, 3.21, 0), (0.15, 0.05, 0.15), 24, 10), mat("filz"), SHELL)
    for side in SIDES:
        star_patch(d, TENT + vec(0, 3.60, 0), 0.24, srgb("ffd75e"), "zauber", np.diag(vec(side, 1, side)), 0.26)
    return d.done()


def tent_cushions():
    d = Ding("Zeltkissen", TENT)
    rng = np.random.default_rng(8)

    def cushion(at, r, tint, name, seed, buttons=()):
        c = TENT + vec(*at)

        def f(p):
            q = p - c
            g = egg(p, c, r) - 0.006 * drift(p, 13, seed)
            pinch = np.sin(np.arctan2(q[:, 2] / r[2], q[:, 0] / r[0]) * 11 + seed + 2 * drift(p, 4, seed))
            g = g + 0.014 * np.abs(pinch) ** 0.5 * step(0.55, 1.0, np.hypot(q[:, 0] / r[0], q[:, 2] / r[2]))
            for bx, bz in buttons:
                g = g + 0.060 * np.exp(-((q[:, 0] - bx) ** 2 + (q[:, 2] - bz) ** 2) / 0.010) * (q[:, 1] > 0)
            return both(g, 0.050 - p[:, 1], 0.03)

        lo, hi = c - vec(*r) - 0.06, c + vec(*r) + 0.06
        d.sculpt(f, (lo, hi), 0.022, int(3500 + 9000 * r[0]), mat(name), lambda v, n: np.asarray(tint, F32) * (0.92 + 0.10 * drift(v, 9, seed))[:, None], reach=0.16, strength=0.8)
        for bx, bz in buttons:
            y = c[1] + r[1] * np.sqrt(max(0.0, 1 - (bx / r[0]) ** 2 - (bz / r[2]) ** 2)) - 0.045
            d.put(egg_mesh((c[0] + bx, y, c[2] + bz), (0.030, 0.016, 0.030), 14, 8), mat("glasur"), GOLD)

    cushion((0, 0.27, -0.87), (1.2, 0.34, 0.55), srgb("b8305f"), "samt", 1.0, [(-0.55, 0.12), (0, 0.16), (0.55, 0.12)])
    cushion((1.13, 0.17, -0.13), (0.37, 0.165, 0.56), srgb("ffb0c6"), "samt", 2.0)
    cushion((-0.62, 0.115, 0.98), (0.27, 0.105, 0.21), srgb("8fd8c4"), "plüsch", 3.0)
    return d.done()


def basket():
    """Woven willow around upright stakes"""
    at = TENT + vec(-0.99, 0.04, 0.32)
    d = Ding("Weidenkorb", at)
    m = 98
    a = np.linspace(0, 2 * np.pi, m + 1)

    def ring(y, grow=1.0, weave=0.0, phase=0):
        c, s = np.cos(a), np.sin(a)
        k = (np.abs(c) ** 4 + np.abs(s) ** 4) ** -0.25
        x, z = 0.350 * grow * k * c, 0.265 * grow * k * s
        n = unit(np.stack([x / 0.35**2, 0 * a, z / 0.265**2], 1))
        return (np.stack([x, np.full(m + 1, y), z], 1) + n * (weave * np.cos(a * 14 + phase * np.pi))[:, None] + at).astype(F32)

    for i in range(9):
        y = 0.022 + 0.027 * i
        tint = [srgb("d9995a"), srgb("eab876"), srgb("c9854a")][i % 3]
        d.put(tube(ring(y, 0.93 + 0.010 * i, 0.012, i), 0.0155, 5), mat("holz"), tint)
    for i in range(28):
        k = round((i + 0.5) / 28 * m)
        low, high = ring(0.0, 0.93)[k], ring(0.262, 1.02)[k]
        d.put(tube(np.linspace(low, high, 5).astype(F32), 0.010, 6), mat("holz"), srgb("b87440"))
    for turn in (0, 1):
        d.put(tube(ring(0.268, 1.03, 0.016, turn), 0.017, 7), mat("holz"), srgb("f0c384"))
    v, t, n = egg_mesh(at + vec(0, 0.045, 0), (0.33, 0.03, 0.25), 24, 8)
    d.put((v, t, n), mat("filz"), srgb("ffe0b0"))
    return d.done()


# --- walls and window -------------------------------------------------------------------


def wall_butterfly():
    """Quilted felt wings that breathe slowly in front of the wall"""
    c = vec(4.916, 4.62, -4.36)
    d = Ding("Wandfalter", c)

    def body(p):
        q = p - c
        r = 0.105 + 0.022 * np.sin(q[:, 1] * 38) * (q[:, 1] < 0.12)
        f = np.hypot(np.hypot(q[:, 0], q[:, 2] - 0.10), np.maximum(np.abs(q[:, 1] + 0.05) - 0.36, 0)) - r
        return join(f, ball(q, (0, 0.40, 0.12), 0.125), 0.04)

    d.sculpt(body, (c + vec(-0.2, -0.6, -0.05), c + vec(0.2, 0.6, 0.30)), 0.014, 5000, mat("plüsch"), lambda v, n: blend(np.repeat(srgb("74346b")[None], len(v), 0), srgb("ffb24e"), step(0.1, 0.6, np.sin((v[:, 1] - c[1]) * 38)) * step(0.14, 0.10, v[:, 1] - c[1])))
    for s in SIDES:
        d.put(egg_mesh(c + vec(s * 0.046, 0.425, 0.232), (0.021, 0.027, 0.016), 14, 9), mat("lack"), INK)
        d.put(egg_mesh(c + vec(s * 0.046 - 0.006, 0.436, 0.246), (0.007, 0.008, 0.004), 8, 5), mat("lack"), WHITE)
        d.put(egg_mesh(c + vec(s * 0.080, 0.380, 0.215), (0.024, 0.016, 0.010), 12, 7), mat("filz"), srgb("ff93a5"))
        line = spline([(s * 0.04, 0.50, 0.12), (s * 0.12, 0.68, 0.14), (s * 0.25, 0.75, 0.15), (s * 0.30, 0.67, 0.15), (s * 0.235, 0.64, 0.15)], 26) + c
        d.put(tube(line, 0.013, 8), mat("filz"), srgb("74346b"))
        pompom(d, line[-1], 0.034, GOLD)
    d.put(tube(spline([(-0.030, 0.375, 0.243), (0, 0.360, 0.248), (0.030, 0.375, 0.243)], 9) + c, 0.006, 6), mat("lack"), INK)
    objects = [d.done()]
    for s, side in ((-1, "L"), (1, "R")):
        hinge = c + vec(s * 0.05, 0, 0.09)
        d = Ding(f"Wandfalter.{side}", hinge)
        for lower, (root, heading, reach, wide) in enumerate([((0.0, 0.16), 0.60, 1.20, 0.64), ((0.0, -0.10), -0.82, 0.90, 0.62)]):
            u, w = np.meshgrid(np.linspace(0, 1, 28), np.linspace(-1, 1, 55), indexing="ij")
            lobes = 1 + 0.050 * np.abs(np.sin(w * np.pi * 3)) * step(0.5, 1, u) - 0.15 * w**2
            far = u * reach * lobes
            a = heading + w * wide * (0.50 + 0.50 * u)

            def place(far, a, z):
                return np.stack([s * (root[0] + far * np.cos(a)), root[1] + far * np.sin(a), z], -1) + hinge

            lanes = np.abs(np.sin(w * np.pi * 3))
            rim = np.clip(1 - u, 0, 1) ** 0.4 * np.clip(1 - np.abs(w), 0, 1) ** 0.35
            z = 0.018 + 0.085 * rim * (0.45 + 0.55 * lanes**0.5) * step(0, 0.15, u) - 0.05 * lower
            tones = [srgb("b52a5e"), srgb("ee4f7d"), srgb("ff9c5a"), srgb("ffd97f")] if not lower else [srgb("8f3f9a"), srgb("d94f94"), srgb("ff8f7a"), srgb("ffcf8a")]
            c0 = np.repeat(tones[3][None], u.size, 0)
            uu, ww, ll = u.ravel(), w.ravel(), lanes.ravel()
            c0 = blend(c0, tones[2], step(0.22, 0.42, uu + 0.05 * ll))
            c0 = blend(c0, tones[1], step(0.50, 0.68, uu + 0.07 * ll))
            c0 = blend(c0, tones[0], step(0.80, 0.90, uu + 0.02 * ll))
            c0 = blend(c0, tones[0], step(0.88, 0.97, np.abs(ww)))
            c0 = c0 * (0.70 + 0.32 * rim.ravel() ** 0.5)[:, None] * (0.80 + 0.24 * ll**0.5)[:, None]
            cloth(d, "filz", place(far, a, z), c0, (0, 0, 1), 0)
            edge = place(far, a, z)
            loop = np.concatenate([edge[:, 0], edge[-1, 1:], edge[::-1, -1][1:]])
            d.put(tube(loop.astype(F32), 0.020, 8), mat("filz"), srgb("74346b"))
            for k in range(1, 6):
                w0 = -1 + k / 3
                uu = np.linspace(0.06, 0.93, 30)
                lob = 1 + 0.050 * abs(np.sin(w0 * np.pi * 3)) * step(0.5, 1, uu) - 0.15 * w0**2
                line = place(uu * reach * lob, heading + w0 * wide * (0.5 + 0.5 * uu), 0.052 + 0 * uu - 0.05 * lower)
                d.put(stitches(line, 0.040, 0.022, 0.0070, n=4), mat("filz"), srgb("74346b"))
            for k in range(6):
                w0 = -1 + (k + 0.5) / 3
                lob = 1.05 - 0.15 * w0**2
                at = place(0.875 * reach * lob, heading + w0 * wide * 0.94, 0.085 - 0.05 * lower)
                d.put(egg_mesh(at, (0.044, 0.044, 0.024), 16, 9), mat("glasur"), srgb("fff3e2"))
                at = place(0.60 * reach * lob, heading + w0 * wide * 0.80, 0.100 - 0.05 * lower)
                star_patch(d, at, 0.042, srgb("ffe08a"), spin=k)
        objects.append(d.done())
    return objects


def net_curtains():
    """Light cloth beside the garden door. It moves in the draught."""
    d = Ding("Gardinen")
    y0, z = 4.86, -4.20
    d.put(tube(np.linspace((-1.72, y0, z), (2.44, y0, z), 12).astype(F32), 0.034, 14), mat("holz"), srgb("e9b277"))
    for x in (-1.76, 2.48):
        d.put(egg_mesh((x, y0, z), (0.066, 0.066, 0.066), 18, 11), mat("holz"), srgb("e9b277"))
    rng = np.random.default_rng(3)
    for s, xs in ((-1, (-1.60, -0.78)), (1, (2.32, 1.50))):
        v, u = grid(46, 57)
        y = y0 - 0.02 - 4.72 * v
        wall, free = xs
        # Wide at the rod, gathered at the ribbon, loose above the floor
        pull = step(0.0, 0.66, v) * step(1.10, 0.70, v)
        inner = free + (wall - free) * (0.55 * pull)
        outer = wall + (free - wall) * 0.08 * pull
        x = outer + (inner - outer) * u
        fold = folds(u, v, 7, 2.0 + s, 0.9)
        points = np.stack([x, y, z + 0.052 * fold * (0.5 + 0.5 * step(0, 0.08, v)) + 0.02], -1)
        loose = np.clip(np.abs(np.sin(v * np.pi / 0.68)) * (v < 0.68) * 0.45 + step(0.68, 1.0, v) * 0.95, 0, 1) * (0.35 + 0.65 * u)
        base = blend(np.repeat(srgb("fffaf4")[None], u.size, 0), srgb("ffd3de"), step(0.90, 0.93, v).ravel()) .reshape(*u.shape, 3)
        cloth(d, "gardine", points, shaded(base, fold, 0.80), (0, 0, 1), 0.006, loose)
        k = 31
        d.put(tube(np.stack([np.linspace(outer[k, 0], inner[k, 0], 14), np.full(14, y[k, 0]), z + 0.02 + 0.10 * np.sin(np.linspace(0, np.pi, 14))], 1).astype(F32), 0.030, 9, flat=0.4), mat("filz"), srgb("ff9db6"))
        heart_patch(d, ((outer[k, 0] + inner[k, 0]) / 2, y[k, 0], z + 0.125), 0.14, srgb("f0648f"))
    return d.done()


def outlook():
    """The garden as seen through the door: a small stage behind the wall"""
    d = Ding("Ausblick")
    rng = np.random.default_rng(12)
    ground = lambda x, z: 0.02 + 1.75 * step(-5.6, -9.6, z) + 0.30 * step(-5.4, -7.5, z) * np.sin(x * 0.9 + 0.6) * 0.6
    path = lambda x, z: step(0.42, 0.30, np.abs(x - 0.35 - 0.75 * np.sin((z + 4.6) * 0.75)))
    v, u = grid(40, 70)
    x, z = -6 + 13 * u, -4.66 - 5.3 * v
    q = np.stack([x, 0 * x, z], -1).reshape(-1, 3)
    c = blend(np.repeat(srgb("5fae55")[None], x.size, 0), srgb("a5d468"), flecks(q, 0.9, 2.0))
    c = blend(c, srgb("e9c08c"), path(x, z).ravel())
    cloth(d, "wiese außen", np.stack([x, ground(x, z), z], -1), c, (0, 1, 0), 0)
    m = 5200
    x, z = rng.uniform(-4.2, 5.2, m), -4.7 - 4.3 * rng.random(m) ** 1.3
    keep = path(x, z) < 0.3
    x, z = x[keep], z[keep]
    p = np.stack([x, ground(x, z), z], 1)
    tint = blend(np.repeat(srgb("58a84c")[None], len(x), 0), srgb("b4dc6c"), rng.random(len(x)))
    grass(d, mat("halm außen"), p, rng.uniform(0.10, 0.24, len(x)), tint, rng, 0.016, 0.5)
    shape, shade_, mask = flower_shape(5, 0.35, 0.42, 2, across=(-1, 0, 1), bead=(6, 4))
    m = 260
    x, z = rng.uniform(-3.6, 4.6, m), -4.95 - 3.6 * rng.random(m)
    keep = path(x, z) < 0.2
    x, z = x[keep], z[keep]
    tint = np.array([srgb(c) for c in ("ff7fa8", "fff4e4", "ffd05e", "b99cf5", "ff8f6b")])[rng.integers(0, 5, len(x))]
    strew(d, shape, mat("blüte außen"), tint, np.stack([x, ground(x, z) + rng.uniform(0.12, 0.26, len(x)), z], 1), axes(rng.normal(0, 0.25, (len(x), 3)) + vec(0, 1, 0.5), rng.uniform(0, 6, len(x))), rng.uniform(0.055, 0.095, len(x)), shade_, mask, loose=0.8)
    # White fence with round heads and a climbing rose
    for i in range(24):
        x = -2.75 + 0.27 * i
        if 0.05 < x - 0.35 + 0.35 < 0.75:
            continue
        y = float(ground(np.array(x), np.array(-5.55)))
        tall = 0.80 + 0.035 * np.sin(i * 1.7)
        d.sculpt(lambda p: join(box(p, (x, y + tall / 2 - 0.05, -5.55), (0.078, tall / 2, 0.022), 0.015), egg(p, (x, y + tall - 0.055, -5.55), (0.080, 0.095, 0.024)), 0.01), (vec(x - 0.12, y - 0.14, -5.62), vec(x + 0.12, y + tall + 0.08, -5.48)), 0.018, 420, mat("anstrich außen"), WHITE)
    for y in (0.24, 0.60):
        for a, b in ((-2.9, 0.02), (0.80, 3.7)):
            d.put(tube(np.linspace((a, y + 0.02, -5.59), (b, y + 0.02, -5.59), 6).astype(F32), 0.030, 8), mat("anstrich außen"), srgb("f6ebdc"))
    leaf = leaf_shape(0.38, 0.22, 0.2, 2)
    greens = [srgb("3f9450"), srgb("5fb457"), srgb("8ccb5d"), srgb("4aa36a")]
    for at, r, count, size, palette in [
        ((-1.55, 0.42, -6.15), (0.75, 0.55, 0.45), 1100, 0.15, greens),
        ((2.35, 0.45, -6.10), (0.85, 0.60, 0.45), 1250, 0.15, greens),
        ((-1.25, 2.55, -7.7), (1.15, 0.95, 0.8), 1900, 0.215, greens),
        ((2.10, 2.75, -8.0), (1.25, 1.05, 0.8), 1900, 0.215, [srgb("ff9fbe"), srgb("ffc4d4"), srgb("f77fa8"), srgb("ffe0e6")]),
        ((0.35, 2.45, -9.0), (0.85, 0.75, 0.5), 900, 0.205, greens),
        ((4.3, 2.3, -8.0), (1.0, 0.9, 0.7), 1000, 0.215, greens),
        ((-3.6, 2.3, -7.8), (1.1, 0.9, 0.7), 1100, 0.215, greens),
    ]:
        at, r = vec(*at), vec(*r)
        parts = np.stack([at, at + r * vec(-0.55, -0.25, 0.2), at + r * vec(0.58, -0.18, 0.15), at + r * vec(0.1, 0.35, -0.1)])
        crown(d, mat("blatt außen"), parts, np.stack([r * 0.72, r * 0.55, r * 0.58, r * 0.55]), count, palette, rng, size, leaf)
        if at[1] > 1.5:
            foot = vec(at[0] + 0.05, float(ground(at[0], at[2])) - 0.1, at[2])
            d.put(tube(spline([foot, (foot + at) / 2 + vec(0.06, 0, 0), at], 14), np.linspace(0.15, 0.07, 14), 10), mat("rinde außen"), srgb("8a5a3c"))
        else:
            m = 34
            way = unit(rng.normal(size=(m, 3)) + vec(0, 0.3, 0.9))
            strew(d, shape, mat("blüte außen"), [srgb("ff86ab"), srgb("ffe3ea")][int(at[0] > 0)], at + way * r * 0.92, axes(way, rng.uniform(0, 6, m)), rng.uniform(0.06, 0.10, m), shade_, mask, loose=0.3)
    # Sky with a warm horizon and soft clouds
    v, u = grid(20, 40)
    a = (u - 0.5) * 2.2
    p = np.stack([0.4 + 9.0 * np.sin(a), 0.4 + 7.6 * v, -4.2 - 6.2 * np.cos(a)], -1)
    c = blend(np.repeat(srgb("ffe9c9")[None], v.size, 0), srgb("a9e0f8"), step(0.12, 0.42, v).ravel())
    c = blend(c, srgb("63bdf0"), step(0.40, 1.0, v).ravel())
    cloth(d, "himmel außen", p, c, (0, 0, 1), 0)
    for cx, cy, cz, s in [(-0.95, 4.15, -9.7, 0.62), (1.55, 4.55, -9.8, 0.75), (0.45, 3.75, -10.0, 0.45), (3.1, 3.9, -9.4, 0.6), (-2.8, 4.7, -9.3, 0.7)]:
        def cloud(p):
            f = egg(p, (cx, cy, cz), (0.9 * s, 0.30 * s, 0.3 * s))
            for dx, dy, r in [(-0.45, 0.12, 0.34), (0.05, 0.28, 0.45), (0.48, 0.12, 0.33), (-0.15, 0.10, 0.36)]:
                f = join(f, ball(p, (cx + dx * s, cy + dy * s, cz), r * s), 0.10 * s)
            return f - 0.02 * drift(p, 7, 1.0)

        d.sculpt(cloud, (vec(cx - 1.1 * s, cy - 0.4 * s, cz - 0.6 * s), vec(cx + 1.1 * s, cy + 0.9 * s, cz + 0.6 * s)), 0.05 * s, 2600, mat("himmel außen"), lambda v, n: blend(np.repeat(srgb("cfe3f5")[None], len(v), 0), srgb("fffaf2"), step(-0.6, 0.5, n[:, 1])), strength=0.12)
    return d.done()


def far_walls():
    """The side walls go on past the floor for the wide view of the title. They
    have no back, so a camera outside of the room still looks in."""
    d = Ding("Vorraum")
    for s in SIDES:
        for y0, y1, x, code in [(1.56, 9.0, 7.498, "fbe9df"), (0.0, 1.56, 7.462, "fbc4d2"), (1.53, 1.61, 7.37, "fff8ee"), (0.0, 0.24, 7.395, "fff8ee"), (5.79, 5.905, 7.41, "fff8ee")]:
            v, u = grid(2, 2)
            points = np.stack([np.full((2, 2), s * x), y0 + (y1 - y0) * v, 4.54 + 5.5 * u], -1)
            shape = sheet(points.astype(F32))
            if shape[2][0, 0] * s > 0:
                shape = (shape[0], shape[1][:, ::-1], -shape[2])
            d.put(shape, mat("putz" if y1 > 8 else "anstrich"), srgb(code))
        for i in range(15):
            z = 4.71 + 0.363 * i
            v, u = grid(2, 2)
            shape = sheet(np.stack([np.full((2, 2), s * 7.44), 0.1 + 1.4 * v, z - 0.022 + 0.044 * u], -1).astype(F32))
            if shape[2][0, 0] * s > 0:
                shape = (shape[0], shape[1][:, ::-1], -shape[2])
            d.put(shape, mat("anstrich"), srgb("ffd5df"))
    return d.done()


def mobile():
    """Little things on threads above the bed. Each one swings by itself."""
    objects = []
    top = 6.3
    pieces = [(-2.95, 4.92, "star"), (-3.42, 5.20, "cloud"), (-3.92, 4.86, "moon"), (-4.40, 5.16, "heart"), (-4.86, 4.95, "star")]
    for i, (x, y, kind) in enumerate(pieces):
        at = vec(x, y, -3.95)
        d = Ding(f"Mobile.{i + 1}", (x, top, -3.95))
        d.put(tube(np.linspace((x, top, -3.95), at + vec(0, 0.13, 0), 5).astype(F32), 0.0045, 5), mat("filz"), WHITE)
        pompom(d, at + vec(0, 0.21, 0), 0.026, [PINK, GOLD, MINT, LILAC, SKY][i])
        for side in SIDES:
            turn = np.diag(vec(side, 1, side))
            if kind == "star":
                star_patch(d, at, 0.165, srgb("ffd15c"), "filz", turn, 0.32)
            elif kind == "heart":
                heart_patch(d, at - vec(0, 0.01, 0), 0.27, srgb("f3769b"), "filz", turn, 0.22)
        if kind == "cloud":
            f = lambda p: join(join(ball(p, at, 0.105), ball(p, at + vec(-0.115, -0.025, 0), 0.075), 0.03), ball(p, at + vec(0.115, -0.03, 0), 0.080), 0.03)
            d.sculpt(f, (at - 0.24, at + 0.24), 0.014, 2200, mat("plüsch"), srgb("f4fbff"), strength=0.3)
        if kind == "moon":
            f = lambda p: cut(ball((p - at) * vec(1, 1, 1.9), (0, 0, 0), 0.165) * 0.7, ball((p - at) * vec(1, 1, 1.0), (0.085, 0.035, 0), 0.135), 0.02)
            d.sculpt(f, (at - 0.22, at + 0.22), 0.011, 2600, mat("filz"), srgb("ffe9a8"), strength=0.3)
        objects.append(d.done())
    return objects


def garland():
    """A rope with flags below the ceiling"""
    d = Ding("Wimpelkette")
    tones = [srgb(c) for c in ("ff7fa6", "ffd25e", "7fd3c8", "a48cf2", "ff9a62", "7fc4ee")]
    n = 0
    for x0, x1 in [(-7.3, -4.4), (-4.4, -1.5), (2.25, 4.0), (5.9, 7.3)]:
        t = np.linspace(0, 1, 40)
        hang = 0.115 * (x1 - x0)
        rope = np.stack([x0 + (x1 - x0) * t, 5.72 - hang * 4 * t * (1 - t), np.full(40, -4.36)], 1).astype(F32)
        d.put(tube(rope, 0.014, 7), mat("filz"), WHITE)
        flags = int((x1 - x0) / 0.33)
        for i in range(flags):
            f = (i + 0.5) / flags
            v, u = grid(9, 9)
            w = (u * 2 - 1) * 0.125 * (1 - v)
            s = f + w / (x1 - x0)
            y = 5.72 - hang * 4 * s * (1 - s) - 0.31 * v
            z = -4.35 + 0.028 * np.sin(v * 3 + i) * v
            stripe = step(0.10, 0.20, np.abs((v * 3 + 0.5) % 1 - 0.5))[..., None] if n % 3 == 0 else np.ones((*v.shape, 1))
            c = tones[n % 6] * stripe + WHITE * (1 - stripe)
            cloth(d, "gardine", np.stack([x0 + (x1 - x0) * f + w, y, z], -1), c, (0, 0, 1), 0.006, (v**1.3) * 0.7)
            n += 1
    return d.done()


def all_pieces():
    walls = [tent_wall("Eingang.3", 3, 3), tent_wall("Zeltstoff", 4, 16), tent_wall("Eingang.17", 17, 17)]
    return [
        rug(),
        *cat(),
        quilt(),
        pillow("Kissen.Wolke", -5.62, False),
        pillow("Kissen.Muster", -2.10, True),
        den_curtains(),
        tent_floor(),
        *walls,
        tent_roof(),
        tent_cushions(),
        basket(),
        *wall_butterfly(),
        net_curtains(),
        outlook(),
        *mobile(),
        garland(),
        far_walls(),
    ]
