"""The playground behind the rose arch: swing, tower, slide, sandbox and its toys.
Rebuild with Blender -b --factory-startup --python art/spielplatz/build.py

All measurements come from src/playground.rs, so the models fit the way Leonie
climbs, hangs and slides. Every model stands on the origin that
src/playground/show.rs gives it.
"""

import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent / "welt"))
from werkzeug import (  # noqa: E402
    F32,
    Ding,
    around,
    axes,
    ball,
    blend,
    box,
    chain,
    cut,
    drift,
    egg,
    egg_mesh,
    export,
    flecks,
    flower_shape,
    fresh,
    grass,
    heart_field,
    join,
    leaf_shape,
    paint,
    rod,
    sheet,
    solid,
    spline,
    srgb,
    step,
    strew,
    tube,
    turned,
    unit,
    vec,
)

code = (ROOT / "src/playground.rs").read_text()


def number(name):
    return float(re.search(rf"pub const {name}: f32 = (-?[\d.]+);", code)[1])


def numbers(name):
    text = re.search(rf"pub const {name}: [^=]+= \w*\(?\[?([^;]*?)[\])]+;", code, re.S)[1]
    return np.array([float(q) for q in re.findall(r"-?\d+\.?\d*", text)], F32)


ROPE, SEAT, DECK, RAIL, RAIL_Z, RAIL_LONG = (number(k) for k in ("ROPE", "SEAT", "DECK", "RAIL", "RAIL_Z", "RAIL_LONG"))
LADDER_X, NET_X, NET_FOOT, CHUTE_STEP, SAND_TOP, RIM = (number(k) for k in ("LADDER_X", "NET_X", "NET_FOOT", "CHUTE_STEP", "SAND_TOP", "RIM"))
SWING, TOWER, SAND, ARCH, CHUTE, POLE = (numbers(k) for k in ("SWING", "TOWER", "SAND", "ARCH", "CHUTE", "POLE"))
WIDE, DEEP = (float(q) for q in numbers("DECK_HALF"))
SAND_HALF = numbers("SAND_HALF")
assert len(CHUTE) == 9 and SWING[1] == 2.75

fresh()
rng = np.random.default_rng(61)
KINDS = {"holz": 0.55, "quer": 0.55, "anstrich": 0.42, "lack": 0.24, "filz": 0.95, "strick": 0.95, "zelt": 0.92, "gardine": 0.94, "samt": 0.95, "sand": 0.94, "fels": 0.9, "rinde": 0.95, "wiese": 0.95, "halm": 0.7, "blatt": 0.6, "blüte": 0.85, "papier": 0.72, "zauber": 0.3}
mats = {name: paint(name, roughness=rough) for name, rough in KINDS.items()}
PINK, ROSE, GOLD, MINT = srgb("f0588c"), srgb("ffa9c6"), srgb("ffc445"), srgb("5fcfb0")
SKY, LILAC, CREAM, WHITE = srgb("6db9f2"), srgb("b79df0"), srgb("fff0d6"), srgb("fffaf0")
HONEY, OAK, BARK, NIGHT = srgb("e2a862"), srgb("c98a4b"), srgb("8f5a34"), srgb("37306b")
CORAL, LEAF, TEAL, BERRY = srgb("ff7d63"), srgb("7fc65b"), srgb("3fb3b8"), srgb("c93f73")
RAINBOW = [PINK, GOLD, MINT, SKY, LILAC, CORAL]
GREENS = [srgb(c) for c in ("2f8a55", "4aa354", "74b84c", "8dc653", "57a86a")]
SIDES = (-1, 1)
QUARTER = np.pi / 2
leaf, leaf_shade, leaf_tip = leaf_shape(0.30, 0.25, 0.30, 3)
rose = flower_shape(7, 0.75, 0.46, 2, layers=2, across=(-1, 0, 1), bead=(6, 4))
open_ = flower_shape(6, 0.38, 0.44, 2, across=(-1, 0, 1), bead=(6, 4))
daisy = flower_shape(9, 0.12, 0.17, 1, across=(-1, 0, 1), bead=(7, 4))


# --- small helpers ------------------------------------------------------------


def moved(shape, at=(0, 0, 0), turn=None, size=1.0):
    v, t, n = shape
    v = v * size
    if turn is not None:
        v, n = v @ np.asarray(turn, F32), n @ np.asarray(turn, F32)
    return (v + vec(*at)).astype(F32), t, n.astype(F32)


def stick(d, a, b, r, mat, color, n=12, r2=None, rows=2):
    """A round pole with soft ends"""
    a, b = vec(*a), vec(*b)
    r2 = r if r2 is None else r2
    long = np.linalg.norm(b - a)
    k = min(r / long, 0.4)
    s = np.concatenate([[0, 0.12 * k, 0.45 * k, k], np.linspace(k, 1 - k, rows + 2)[1:-1], [1 - k, 1 - 0.45 * k, 1 - 0.12 * k, 1]])
    e = np.minimum(s, 1 - s) / k
    radii = (r + (r2 - r) * s) * np.sqrt(np.clip(1 - (1 - np.clip(e, 0, 1)) ** 2, 0.0004, 1))
    path = a + (b - a) * s[:, None]
    v, t, normal = tube(path.astype(F32), radii.astype(F32), n)
    c = color(v) if callable(color) else color
    d.put((v, t, normal), mats[mat], c)


def grained(tone, seed=0.0):
    return lambda v, n=None: np.repeat(tone[None], len(v), 0) * (0.94 + 0.16 * flecks(v * vec(1, 1, 1), 2.2, seed))[:, None]


def striped(a, b, axis, wide, start=0.0):
    """Bands of paint around a pole"""

    def tint(v, n=None):
        q = ((v[:, axis] - start) / wide) % 1
        return blend(np.repeat(a[None], len(v), 0), b, step(0.02, 0.05, q) * step(0.50, 0.47, q))

    return tint


def slab(d, at, half, mat, color, r=0.02, cell=0.03, count=400, turn=None, strength=0.35, around_=None):
    """A board with round edges"""
    half = np.asarray(half, F32)
    f = lambda p: box(p, (0, 0, 0), half, r)
    v, t, n = solid(f, tuple(-half - 0.02 - cell), tuple(half + 0.02 + cell), min(cell, float(half.min()) * 0.8), count)
    v, t, n = moved((v, t, n), at, turn)
    c = color(v, n) if callable(color) else np.repeat(np.asarray(color, F32)[None], len(v), 0)
    d.put((v, t, n), mats[mat], c * (1 - strength * 0.4 * step(0.2, -0.9, n[:, 1]))[:, None])


def flat(plane, thick, r):
    """A plate with the outline `plane` and round edges, its back at z = 0"""

    def field(p):
        a, b = plane(p) + r, np.abs(p[:, 2] - thick / 2) - thick / 2 + r
        return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - r

    return field


def plate(plane, half, thick, count, r=0.004, cell=0.006):
    pad = 2 * cell
    return solid(flat(plane, thick, r), (-half, -half, -pad), (half, half, thick + pad), cell, count)


def stroke_distance(p, stroke):
    a, b = stroke[:-1], stroke[1:]
    q = p[:, None, :2] - a[None]
    ab = (b - a)[None]
    t = np.clip((q * ab).sum(-1) / np.maximum((ab**2).sum(-1), 1e-9), 0, 1)
    return np.sqrt(((q - ab * t[..., None]) ** 2).sum(-1).min(1))


def pen(strokes, wide):
    lines = [np.asarray(s, F32) for s in strokes]
    return lambda p: np.min([stroke_distance(p, s) for s in lines], 0) - wide


def arc(cx, cy, rx, ry, start, end, n=18):
    a = np.radians(np.linspace(start, end, n))
    return [(cx + rx * np.cos(q), cy + ry * np.sin(q)) for q in a]


LETTERS = {
    "S": [arc(0, 0.42, 0.50, 0.43, 25, 270) + arc(0, -0.43, 0.54, 0.44, 90, -155)],
    "P": [[(-0.46, -0.85), (-0.46, 0.85), (0.05, 0.85)] + arc(0.05, 0.38, 0.47, 0.47, 90, -90) + [(-0.46, -0.09)]],
    "I": [[(0, 0.85), (0, -0.85)]],
    "E": [[(0.48, 0.85), (-0.44, 0.85), (-0.44, -0.85), (0.50, -0.85)], [(-0.44, 0.02), (0.34, 0.02)]],
    "L": [[(-0.44, 0.85), (-0.44, -0.85), (0.50, -0.85)]],
    "A": [[(-0.62, -0.85), (0, 0.88), (0.62, -0.85)], [(-0.38, -0.25), (0.38, -0.25)]],
    "T": [[(-0.56, 0.85), (0.56, 0.85)], [(0, 0.85), (0, -0.85)]],
    "Z": [[(-0.50, 0.85), (0.50, 0.85), (-0.50, -0.85), (0.52, -0.85)]],
}


def heart(size):
    return lambda p: heart_field(p * vec(1, 1, 0), (0, 0, 0), size, 1e-3) / 0.55 - 0.002


def full_heart(size):
    """Like `heart`, with real distances on the inside"""

    def field(p):
        x, y = np.abs(p[:, 0]) / size, p[:, 1] / size + 0.06
        lobe = np.hypot(x - 0.235, y - 0.16) - 0.262
        q = np.stack([x, y, 0 * x], 1)
        d_ = join(lobe, rod(q, (0.235, 0.13, 0), (0.0, -0.50, 0), 0.235, 0.03), 0.10)
        # Fill the middle, where the mirrored halves meet.
        return np.minimum(d_, rod(q, (0, -0.06, 0), (0, -0.40, 0), 0.24, 0.06)) * size

    return field


def star(r, points=5, inner=0.50):
    def field(p):
        a = np.arctan2(p[:, 0], p[:, 1])
        k = np.pi / points
        a = np.abs((a + k) % (2 * k) - k)
        q = np.hypot(p[:, 0], p[:, 1])
        x, y = q * np.sin(a), q * np.cos(a)
        e = inner * r * np.array([np.sin(k), np.cos(k)]) - np.array([0, r])
        out = np.array([-e[1], e[0]]) / np.linalg.norm(e)
        return x * out[0] + (y - r) * out[1]

    return field


def wings(r):
    def field(p):
        x, y = np.abs(p[:, 0]), p[:, 1]
        upper = np.hypot((x - 0.50 * r) / 1.0, (y - 0.30 * r) / 0.88) - 0.47 * r
        lower = np.hypot(x - 0.38 * r, y + 0.42 * r) - 0.33 * r
        body = stroke_distance(np.stack([x, y], 1), np.array([[0, -0.5], [0, 0.55]], F32) * r) - 0.09 * r
        return np.minimum(np.minimum(upper, lower), body)

    return field


HEART, STAR, WINGS = plate(heart(0.30), 0.2, 0.03, 420, 0.010, 0.010), plate(star(0.15), 0.2, 0.03, 420, 0.010, 0.010), plate(wings(0.15), 0.2, 0.03, 520, 0.010, 0.010)


def petal_heads(d, places, ups, sizes, tints, shape=rose, loose=0.1):
    m = len(places)
    strew(d, shape[0], mats["blüte"], tints, np.asarray(places, F32), axes(np.asarray(ups, F32), rng.uniform(0, 6, m)), sizes, shape[1], shape[2], loose=loose)


def leaves(d, places, ups, sizes, loose=0.12):
    m = len(places)
    strew(d, leaf, mats["blatt"], np.stack(GREENS)[rng.integers(0, 5, m)] * rng.uniform(0.85, 1.15, (m, 1)), np.asarray(places, F32), axes(unit(np.asarray(ups, F32)), rng.uniform(0, 6, m)), sizes, leaf_shade, loose=loose, tip=leaf_tip * 0.5)


def cloth(d, shape, color, loose):
    """Thin fabric that is seen from both sides"""
    v, t, n = shape
    d.put((v, t, n), mats["gardine"], color, loose=loose)
    d.put((v, t[:, ::-1], -n), mats["gardine"], color, loose=loose)


def bunting(d, a, b, sag, count, tints, size=0.20):
    """A rope with small flags in the wind"""
    a, b = vec(*a), vec(*b)
    line = lambda t: a + (b - a) * np.asarray(t, F32)[:, None] - vec(0, sag, 0) * (4 * np.asarray(t, F32) * (1 - np.asarray(t, F32)))[:, None]
    d.put(tube(line(np.linspace(0, 1, 24)), 0.011, 5), mats["strick"], CREAM)
    along = unit((b - a) * vec(1, 0, 1))
    for i in range(count):
        t = (i + 0.75) / (count + 0.5)
        c = line([t])[0]
        s, u = np.meshgrid(np.linspace(-1, 1, 5), np.linspace(0, 1, 5), indexing="ij")
        half = size * 0.44 * (1 - u) + 0.004
        grid = c + along * (s * half)[..., None] - vec(0, 1, 0) * (u * size + 0.004)[..., None]
        v, tri, n = sheet(grid.astype(F32))
        tone = tints[i % len(tints)]
        cloth(d, (v, tri, n), np.repeat(tone[None], len(v), 0) * (0.86 + 0.2 * u.reshape(-1))[:, None], 0.10 + 0.75 * u.reshape(-1))


def chute(u):
    f = np.clip(np.asarray(u, np.float64) / CHUTE_STEP, 0, len(CHUTE) - 1)
    i = np.minimum(f.astype(int), len(CHUTE) - 2)
    t = f - i
    get = lambda k: CHUTE[np.clip(k, 0, len(CHUTE) - 1)]
    a, b, c, e = get(i - 1), get(i), get(i + 1), get(i + 2)
    m, n = (c - a) / 2, (e - b) / 2
    return b * (2 * t**3 - 3 * t**2 + 1) + m * (t**3 - 2 * t**2 + t) + c * (3 * t**2 - 2 * t**3) + n * (t**3 - t**2)


# --- the ground ---------------------------------------------------------------
# In the coordinates of the garden, like art/garten/build.py

wood_chips = lambda x, z: np.min(
    [
        np.hypot((x - SWING[0]) / 2.45, (z - SWING[2]) / 2.15) - 1,
        np.hypot((x - 14.4) / 3.4, (z + 3.0) / 1.30) - 1,
        np.hypot((x - 17.3) / 2.5, (z + 1.9) / 1.85) - 1,
        np.hypot((x - 20.0) / 2.05, (z + 3.35) / 1.25) - 1,
    ],
    0,
)
field = Ding("Spielwiese")
x, z = np.meshgrid(np.linspace(10.9, 22.3, 115), np.linspace(-5.0, 4.7, 98), indexing="ij")
q = np.stack([x, 0 * x, z], -1).astype(F32)
edge = wood_chips(x, z) + 0.05 * drift(q.reshape(-1, 3), 1.7, 2.0).reshape(x.shape)
q[..., 1] = 0.016 - 0.075 * step(-0.03, 0.05, edge) + 0.006 * drift(q.reshape(-1, 3), 5.0, 4.0).reshape(x.shape)
v, t, n = sheet(q)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
keep = (v[t][:, :, 1] > -0.05).any(1)
c = blend(np.repeat(srgb("c98d62")[None], len(v), 0), srgb("e0aa78"), flecks(v, 2.4, 3.0)) * (0.82 + 0.2 * step(0.0, -0.25, edge.reshape(-1)))[:, None]
field.put((v, t[keep], n), mats["rinde"], c)
q = np.stack([rng.uniform(11, 22.2, 9000), np.full(9000, 0.020), rng.uniform(-5, 4.7, 9000)], 1).astype(F32)
q = q[wood_chips(q[:, 0], q[:, 2]) < 0.01 - 0.10 * rng.random(9000)][:3000]
m = len(q)
chip = egg_mesh((0, 0, 0), (1, 0.32, 0.45), 5, 3)
tones = np.stack([srgb(c_) for c_ in ("d79c6b", "b87a50", "efc08d", "c68a5a", "e8a98f")])
spin = axes(unit(np.stack([rng.normal(0, 0.22, m), np.ones(m), rng.normal(0, 0.22, m)], 1)), rng.uniform(0, 6.3, m))
strew(field, chip, mats["quer"], tones[rng.integers(0, 5, m)] * rng.uniform(0.85, 1.12, (m, 1)), q, spin, rng.uniform(0.028, 0.062, m))

STONES = [(8.75, -0.35), (9.60, -0.66), (10.45, -0.92), (11.32, -0.95), (12.15, -0.70), (12.98, -0.42), (13.85, -0.36), (14.75, -0.30), (15.60, 0.10), (16.25, 0.80), (16.75, 1.62)]


def slabs(p):
    d = np.full(len(p), 9.0, F32)
    for i, (cx, cz) in enumerate(STONES):
        near = np.hypot(p[:, 0] - cx, p[:, 2] - cz) < 0.8
        if near.any():
            o = p[near] - vec(cx, 0, cz)
            a = np.arctan2(o[:, 2], o[:, 0])
            r = np.hypot(o[:, 0] / 0.37, o[:, 2] / 0.33) * (1 + 0.06 * np.sin(3 * a + i) + 0.035 * np.sin(5 * a + 2 * i))
            d[near] = np.hypot(np.maximum((r - 1) * 0.33 + 0.035, 0), np.maximum(np.abs(o[:, 1] + 0.02) - 0.026, 0)) - 0.035
    return d + 0.004 * drift(p, 9, 2.0)


tint = lambda v, n: blend(np.repeat(srgb("e9c19c")[None], len(v), 0), srgb("d9a78e"), flecks(v, 1.1, 3.0)) * (0.9 + 0.2 * flecks(v, 5, 8.0))[:, None]
field.sculpt(slabs, (vec(8.2, -0.08, -1.5), vec(17.3, 0.09, 2.2)), 0.026, 8200, mats["fels"], tint, reach=0.06)

# Fence with hearts at the back and at the side
pales, ends = [], []
for a in np.arange(11.5, 22.2, 0.27):
    pales.append((a, -5.28, 0))
for b in np.arange(-5.1, 6.4, 0.27):
    pales.append((22.24, b, 1))
for i, (a, b, side) in enumerate(pales):
    high = 0.62 + 0.07 * np.sin(i * 0.9)
    tone = [WHITE, WHITE, ROSE, WHITE, srgb("d8f2e6"), WHITE][i % 6]
    half = vec(0.055, high / 2, 0.018) if side == 0 else vec(0.018, high / 2, 0.055)
    v, t, n = egg_mesh((0, 0, 0), (1, 1, 1), 8, 6)
    # A pale is a board that ends in a round tip.
    v = np.sign(v) * np.abs(v) ** vec(0.45, 0.60, 0.45) * half + vec(a, high / 2 + 0.02, b)
    field.put((v.astype(F32), t, n), mats["anstrich"], np.repeat(tone[None], len(v), 0) * (0.72 + 0.28 * step(0.0, 0.35, v[:, 1]))[:, None])
for h in (0.20, 0.46):
    stick(field, (11.35, h, -5.32), (22.28, h, -5.32), 0.026, "anstrich", WHITE, 7)
    stick(field, (22.28, h, -5.32), (22.28, h, 6.45), 0.026, "anstrich", WHITE, 7)
for i, (a, b) in enumerate([(11.35, -5.3), (14.9, -5.3), (18.6, -5.3), (22.26, -5.3), (22.26, -1.4), (22.26, 2.5), (22.26, 6.45)]):
    tall = 2.55 if i in (0, 3) else 0.92
    stick(field, (a, -0.05, b), (a, tall, b), 0.062, "anstrich", striped(WHITE, RAINBOW[i % 6], 1, 0.42), 12, rows=12)
    field.put(egg_mesh((a, tall + 0.03, b), (0.095, 0.095, 0.095), 14, 10), mats["lack"], GOLD)
bunting(field, (11.35, 2.5, -5.3), (TOWER[0] - 0.1, 5.05, TOWER[2]), 0.55, 17, RAINBOW)
bunting(field, (TOWER[0] + 0.1, 5.05, TOWER[2]), (22.26, 2.5, -5.3), 0.45, 14, RAINBOW)

# Half logs keep the wood chips in and mark the front of the meadow.
for i, a in enumerate(np.arange(11.6, 22.0, 0.30)):
    high = 0.13 + 0.035 * np.sin(i * 1.7)
    v, t, n = egg_mesh((0, 0, 0), (1, 1, 1), 10, 7)
    v = np.sign(v) * np.abs(v) ** vec(0.8, 0.5, 0.8) * vec(0.125, high, 0.10) + vec(a, 0.03, 6.62 + 0.03 * np.sin(i))
    top = step(high * 0.75 + 0.03, high * 0.95 + 0.03, v[:, 1])
    field.put((v.astype(F32), t, n), mats["holz"], blend(np.repeat(OAK[None], len(v), 0), RAINBOW[i % 6], top))

# Flowers and tufts along the fence
spots = np.concatenate([np.stack([rng.uniform(11.5, 22, 260), 0 * np.ones(260), rng.normal(-4.98, 0.13, 260)], 1), np.stack([rng.normal(21.98, 0.11, 230), 0 * np.ones(230), rng.uniform(-5, 6.3, 230)], 1), np.stack([rng.uniform(11.5, 21.9, 190), 0 * np.ones(190), rng.normal(6.92, 0.10, 190)], 1)]).astype(F32)
grass(field, mats["halm"], np.repeat(spots, 5, 0) + rng.normal(0, 0.05, (5 * len(spots), 3)).astype(F32) * vec(1, 0, 1), rng.uniform(0.12, 0.30, 5 * len(spots)), np.stack(GREENS)[rng.integers(0, 5, 5 * len(spots))], rng, 0.013)
tall = rng.uniform(0.16, 0.36, len(spots))
heads = spots + np.stack([rng.normal(0, 0.03, len(spots)), tall, rng.normal(0.02, 0.03, len(spots))], 1)
side = vec(0.005, 0, 0)
v = np.stack([spots - side, spots + side, heads + side, heads - side], 1).reshape(-1, 3).astype(F32)
t = (np.array([[0, 1, 2], [0, 2, 3]])[None] + (np.arange(len(spots)) * 4)[:, None, None]).reshape(-1, 3)
field.put((v, t, np.repeat(vec(0, 0.8, 0.6)[None], len(v), 0)), mats["halm"], srgb("4f9a4c"), loose=np.tile([0, 0, 0.5, 0.5], len(spots)))
ups = unit(np.stack([rng.normal(0, 0.25, len(spots)), np.ones(len(spots)), rng.normal(0.45, 0.2, len(spots))], 1))
petal_heads(field, heads, ups, rng.uniform(0.05, 0.095, len(spots)), np.stack([PINK, ROSE, GOLD, WHITE, LILAC, CORAL])[rng.integers(0, 6, len(spots))], open_, 0.5)
field.done()

# --- rose arch ----------------------------------------------------------------

d = Ding("Rosenbogen")
bend = lambda r, z: np.array([(-r, y, z) for y in (-0.05, 0.4, 0.8, 1.2)] + [(-r * np.cos(a), 1.5 + r * np.sin(a), z) for a in np.linspace(0, np.pi, 19)] + [(r, y, z) for y in (1.2, 0.8, 0.4, -0.05)], F32)
for r in (0.98, 1.14):
    for z in (-0.24, 0.24):
        d.put(tube(spline(bend(r, z), 80), 0.026, 8), mats["anstrich"], WHITE)
way = spline(bend(1.06, 0), 400)
steps = np.linspace(0.035, 0.965, 31)
for s in steps:
    c = way[int(s * 399)]
    stick(d, c + vec(0, 0, -0.27), c + vec(0, 0, 0.27), 0.020, "anstrich", WHITE, 7)
for s in SIDES:
    for z in (-0.24, 0.24):
        d.put(egg_mesh((s * 1.06, 0.02, z), (0.17, 0.07, 0.10), 14, 7), mats["fels"], srgb("d9b9a2"))
# Climbing roses wind around the bars, thick below the sign and thinner on top.
for k in range(4):
    s = np.linspace(0.0 if k % 2 == 0 else 1.0, 0.56 if k % 2 == 0 else 0.44, 150)
    c = way[(s * 399).astype(int)]
    a = s * 34 + k * 2.1
    out = unit(c - np.stack([0 * s, np.minimum(c[:, 1], 1.5), 0 * s], 1))
    vine = c + out * (0.13 * np.cos(a))[:, None] + vec(0, 0, 1) * (0.29 * np.sin(a))[:, None]
    d.put(tube(spline(vine, 150), np.linspace(0.026, 0.010, 150), 6), mats["rinde"], srgb("7f5a3c"))
    m = 620
    i = rng.integers(0, 150, m)
    p = vine[i] + rng.normal(0, 1, (m, 3)) * vec(0.075, 0.075, 0.075)
    leaves(d, p, out[i] * 0.8 + rng.normal(0, 0.6, (m, 3)) + vec(0, 0.1, 0.25), rng.uniform(0.08, 0.16, m))
    m = 74
    i = rng.integers(3, 148, m)
    go = unit(out[i] + rng.normal(0, 0.35, (m, 3)) + vec(0, 0.1, 0.55 * (1 if k < 2 else -0.4)))
    petal_heads(d, vine[i] + go * 0.10, go, rng.uniform(0.06, 0.125, m), np.stack([PINK, ROSE, srgb("ffd9e2"), srgb("ff7da6")])[rng.integers(0, 4, m)])
# The sign leans back a little, so that it can be read from above.
lean = turned(-0.30, 0, 0)
sign = vec(0, 2.86, 0.16)
wave = lambda p: box(p, (0, 0, 0), (0.93, 0.185 + 0.0, 0.028), 0.028) + 0.012 * np.sin(p[:, 0] * 9 + p[:, 1] * 3)
v, t, n = solid(wave, (-1.02, -0.26, -0.07), (1.02, 0.26, 0.07), 0.018, 1500)
v, t, n = moved((v, t, n), sign, lean)
d.put((v, t, n), mats["quer"], grained(srgb("f1c07f"), 2.0)(v))
word = "SPIELPLATZ"
wide = np.array([0.62 if k != "I" else 0.34 for k in word]) * 0.27
at = np.cumsum(wide) - wide / 2 - wide.sum() / 2
for i, k in enumerate(word):
    shape = plate(pen([np.asarray(s, F32) * 0.098 for s in LETTERS[k]], 0.0215), 0.14, 0.026, 520, 0.008, 0.006)
    p = vec(at[i] * 1.05, 0.012 * np.sin(i * 1.9), 0.024)
    d.put(moved(shape, sign + p @ lean, lean @ turned(0, 0, 0)), mats["lack"], [PINK, CORAL, GOLD, LEAF, TEAL, SKY, LILAC, PINK, CORAL, TEAL][i] * 0.82)
for s in SIDES:
    d.put(moved(WINGS, sign + vec(s * 0.98, 0.10, 0.035) @ lean, lean, 0.95), mats["lack"], PINK if s > 0 else LILAC)
    stick(d, (s * 0.62, 2.35, 0), (s * 0.62, 2.80, 0.12), 0.024, "anstrich", WHITE, 8)
d.done()

# --- swing --------------------------------------------------------------------

d = Ding("Schaukelgestell")
top, half = float(SWING[1]), 1.95
stick(d, (0, top, -half), (0, top, half), 0.078, "anstrich", striped(GOLD, CREAM, 2, 0.39, 0.10), 16, rows=60)
for s in SIDES:
    for k in SIDES:
        stick(d, (k * 0.03, top + 0.02, s * 1.8), (k * 0.98, -0.06, s * 1.8), 0.062, "anstrich", striped(TEAL, srgb("bff0e2"), 1, 0.86, 0.12), 14, rows=40)
        d.put(egg_mesh((k * 0.96, 0.0, s * 1.8), (0.13, 0.05, 0.13), 14, 7), mats["fels"], srgb("d9b9a2"))
    stick(d, (-0.60, 1.05, s * 1.8), (0.60, 1.05, s * 1.8), 0.040, "anstrich", GOLD, 10)
    d.put(egg_mesh((0, top, s * half), (0.115, 0.115, 0.09), 18, 12), mats["lack"], PINK)
    for side in (0, np.pi):
        turn = turned(0, side, 0)
        d.put(moved(HEART, vec(0, 1.27, s * 1.8), turn, 0.8), mats["lack"], PINK)
    stick(d, (0, 1.05, s * 1.8), (0, 1.22, s * 1.8), 0.022, "anstrich", GOLD, 8)
    # A small vine climbs up one leg.
    vine = spline([(s * 0.95, 0, s * 1.86), (s * 0.80, 0.45, s * 1.90), (s * 0.70, 0.80, s * 1.74), (s * 0.55, 1.25, s * 1.88), (s * 0.40, 1.60, s * 1.78)], 40)
    d.put(tube(vine, np.linspace(0.016, 0.006, 40), 5), mats["halm"], srgb("5c9a4c"))
    i = rng.integers(0, 40, 110)
    leaves(d, vine[i] + rng.normal(0, 0.05, (110, 3)), rng.normal(0, 0.6, (110, 3)) + vec(0, 0.2, 0.5), rng.uniform(0.06, 0.12, 110))
    i = rng.integers(4, 40, 15)
    petal_heads(d, vine[i] + rng.normal(0, 0.05, (15, 3)) + vec(0, 0, 0.05 * s), np.repeat(vec(0, 0.3, 1.0)[None], 15, 0), rng.uniform(0.045, 0.075, 15), WHITE, open_)
for s in SIDES:
    for k in SIDES:
        a = np.linspace(0, 2 * np.pi, 17)
        c = vec(0, top, s * SEAT + k * 0.235)
        d.put(tube((c + np.stack([0.092 * np.cos(a), 0.092 * np.sin(a), 0 * a], 1)).astype(F32), 0.016, 7), mats["lack"], srgb("8d93a8"))
d.done()

for number_, (tone, mark, badge) in enumerate([(PINK, GOLD, HEART), (TEAL, CREAM, STAR)], 1):
    d = Ding(f"Schaukelsitz{number_}")
    for k in SIDES:
        z = k * 0.235
        for strand in range(3):
            y = np.linspace(-0.10, -ROPE - 0.03, 120)
            a = y * 42 + strand * 2 * np.pi / 3
            d.put(tube(np.stack([0.0085 * np.cos(a), y, z + 0.0085 * np.sin(a)], 1).astype(F32), 0.0095, 5), mats["strick"], [CREAM, srgb("f6dcb0"), tone * 0.4 + CREAM * 0.6][strand])
        for i, y in enumerate((-0.30, -0.39, -0.48)):
            d.put(egg_mesh((0, y, z), (0.036, 0.040, 0.036), 14, 9), mats["lack"], [GOLD, tone, WHITE][i])
        d.put(egg_mesh((0, -ROPE - 0.055, z), (0.030, 0.026, 0.030), 12, 8), mats["lack"], GOLD)
    f = lambda p: box(p, (0, -ROPE - 0.020, 0), (0.125, 0.0235, 0.29), 0.018) + 0.10 * p[:, 2] ** 2 * -0.4
    d.sculpt(f, (vec(-0.17, -ROPE - 0.09, -0.34), vec(0.17, -ROPE + 0.05, 0.34)), 0.014, 900, mats["anstrich"], lambda v, n: blend(np.repeat(tone[None], len(v), 0), srgb("ffe3bd"), 0.6 * step(0.020, 0.004, 0.125 - np.abs(v[:, 0]))), strength=0.2)
    for z in (-0.12, 0.12):
        d.put(moved(badge, (0, -ROPE - 0.012, z), turned(-QUARTER, 0, 0) @ turned(0, QUARTER, 0), 0.42), mats["lack"], mark)
    d.done()

# --- tower --------------------------------------------------------------------

d = Ding("Spielturm")
POSTS = [(sx * WIDE, sz * DEEP) for sx in SIDES for sz in SIDES]
for i, (a, b) in enumerate(POSTS):
    stick(d, (a, -0.06, b), (a, 4.22, b), 0.080, "anstrich", striped(WHITE, [PINK, TEAL, GOLD, LILAC][i], 1, 0.56, 0.05), 16, rows=60)
    d.put(egg_mesh((a, 0, b), (0.15, 0.06, 0.15), 14, 7), mats["fels"], srgb("d9b9a2"))
# The deck of single planks
for i, a in enumerate(np.linspace(-WIDE + 0.06, WIDE - 0.06, 13)):
    slab(d, (a, DECK - 0.035, 0), (0.092, 0.034, DEEP + 0.13), "holz", grained([HONEY, srgb("ecb878"), srgb("d79a58")][i % 3], i), 0.016, 0.03, 130)
for b in (-DEEP, DEEP):
    stick(d, (-WIDE - 0.10, DECK - 0.11, b), (WIDE + 0.10, DECK - 0.11, b), 0.055, "anstrich", GOLD, 12)
for a in (-WIDE, WIDE):
    stick(d, (a, DECK - 0.11, -DEEP - 0.10), (a, DECK - 0.11, DEEP + 0.10), 0.055, "anstrich", GOLD, 12)

# The little house below: planks painted like a summer sky
WALL = [srgb("8fdcd0"), srgb("a4e5d8"), srgb("7fd2c8")]
for i, a in enumerate(np.linspace(-1.05, 1.05, 11)):
    for b in SIDES:
        slab(d, (a, 0.88, b * 0.93), (0.100, 0.90, 0.028), "holz", WALL[i % 3], 0.014, 0.05, 90)
for i, b in enumerate(np.linspace(-0.84, 0.84, 9)):
    for a in SIDES:
        slab(d, (a * 1.13, 0.88, b), (0.028, 0.90, 0.098), "holz", WALL[(i + 1) % 3], 0.014, 0.05, 90)


def window(at, turn, r=0.19):
    a = np.linspace(0, 2 * np.pi, 33)
    d.put(moved(egg_mesh((0, 0, 0), (r, r, 0.02), 26, 8), at, turn), mats["zauber"], srgb("ffcf74"))
    d.put(moved(tube(np.stack([r * np.cos(a), r * np.sin(a), 0 * a + 0.012], 1).astype(F32), 0.030, 9), at, turn), mats["anstrich"], WHITE)
    for p, q in (((0, -r, 0.02), (0, r, 0.02)), ((-r, 0, 0.02), (r, 0, 0.02))):
        d.put(moved(tube(np.array([p, q], F32), 0.013, 6), at, turn), mats["anstrich"], WHITE)


def flower_box(at, turn, half=0.26):
    f = lambda p: box(p, (0, 0, 0.07), (half, 0.055, 0.065), 0.02)
    v, t, n = solid(f, (-half - 0.06, -0.12, -0.05), (half + 0.06, 0.12, 0.19), 0.024, 300)
    d.put(moved((v, t, n), at, turn), mats["quer"], srgb("c97a4a"))
    m = 9
    p = np.stack([np.linspace(-half + 0.04, half - 0.04, m), 0.095 + 0.02 * np.sin(np.arange(m) * 2.0), np.full(m, 0.08)], 1)
    go = np.stack([0.2 * np.sin(np.arange(m) * 3.0), np.full(m, 0.7), np.full(m, 0.8)], 1)
    leaves(d, np.repeat((p - vec(0, 0.03, 0)) @ turn + vec(*at), 3, 0), np.repeat(go @ turn, 3, 0) + rng.normal(0, 0.5, (3 * m, 3)), rng.uniform(0.07, 0.12, 3 * m))
    petal_heads(d, p @ turn + vec(*at), go @ turn, rng.uniform(0.05, 0.075, m), np.stack([PINK, WHITE, GOLD])[np.arange(m) % 3])


front, right = turned(0, 0, 0), turned(0, QUARTER, 0)
right = right if (vec(0, 0, 1) @ right)[0] > 0 else turned(0, -QUARTER, 0)
window((0.0, 1.18, 0.965), front, 0.16)
flower_box((0.0, 0.88, 0.955), front, 0.17)
window((1.165, 1.16, -0.02), right, 0.21)
flower_box((1.155, 0.80, -0.02), right, 0.28)
d.put(moved(HEART, (1.165, 0.42, -0.60), right, 0.9), mats["lack"], PINK)
d.put(moved(STAR, (1.165, 0.42, 0.62), right, 0.9), mats["lack"], GOLD)

# Railing with small hearts, open wherever a way leads down
high = 0.55


def railing(x0, z0, x1, z1, tint):
    a, b = vec(x0, DECK, z0), vec(x1, DECK, z1)
    long = np.linalg.norm(b - a)
    stick(d, a + vec(0, high, 0), b + vec(0, high, 0), 0.036, "anstrich", tint, 10)
    for k in np.linspace(0, 1, max(2, int(long / 0.15) + 1)):
        c = a + (b - a) * k
        stick(d, c, c + vec(0, high, 0), 0.020, "anstrich", WHITE, 7)


railing(-WIDE, -DEEP, WIDE, -DEEP, PINK)
railing(-WIDE, -DEEP, -WIDE, -0.66, TEAL)
railing(-WIDE, 0.66, -WIDE, DEEP, TEAL)
railing(-WIDE, DEEP, -0.98, DEEP, GOLD)
railing(-0.24, DEEP, 0.10, DEEP, GOLD)
railing(1.10, DEEP, WIDE, DEEP, GOLD)
stick(d, (WIDE, DECK, 0.085), (WIDE, 4.12, 0.085), 0.042, "anstrich", LILAC, 10)

# Tent roof with stripes and a wavy hem
BASE, PEAK, OVER = 4.12, 5.22, 0.30
a = np.linspace(0, 2 * np.pi, 129)[:-1]
square = np.maximum(np.abs(np.cos(a)) ** 7 + np.abs(np.sin(a)) ** 7, 1e-6) ** (-1 / 7)
rows = []
for s in np.linspace(0.015, 1, 15):
    flare = s ** 1.12
    y = PEAK - (PEAK - BASE) * s**0.80
    rows.append(np.stack([(WIDE + OVER) * flare * square * np.cos(a), y - 0.10 * s * np.abs(np.cos(2 * a)) ** 3, (DEEP + OVER) * flare * square * np.sin(a)], 1))
for h in (0.05, 0.12, 0.20):
    drop = h * (0.62 + 0.38 * np.abs(np.sin(a * 8)))
    rows.append(rows[14] * vec(1.004, 1, 1.004) - np.stack([0 * a, drop, 0 * a], 1))
v, t, n = sheet(np.array(rows, F32), wrap=True)
if (n[:, 1]).mean() < 0:
    t, n = t[:, ::-1], -n
ring_ = np.tile(a, len(rows))
row = np.repeat(np.arange(len(rows)), len(a))
stripe = step(-0.12, 0.12, np.sin(ring_ * 8))
c = blend(np.repeat(CREAM[None], len(v), 0), PINK, stripe)
c = blend(c, GOLD, (row >= 16).astype(F32))
d.put((v, t, n), mats["zelt"], c * (0.86 + 0.14 * step(BASE - 0.2, PEAK, v[:, 1]))[:, None])
d.put((v * vec(0.985, 1, 0.985) - vec(0, 0.02, 0), t[:, ::-1], -n), mats["zelt"], c * 0.62)
for sx in SIDES:
    stick(d, (sx * WIDE, 4.12, -DEEP), (sx * WIDE, 4.12, DEEP), 0.045, "anstrich", WHITE, 9)
for sz in SIDES:
    stick(d, (-WIDE, 4.12, sz * DEEP), (WIDE, 4.12, sz * DEEP), 0.045, "anstrich", WHITE, 9)
stick(d, (0, PEAK - 0.12, 0), (0, PEAK + 0.72, 0), 0.028, "anstrich", GOLD, 9)
d.put(egg_mesh((0, PEAK + 0.74, 0), (0.06, 0.06, 0.06), 14, 9), mats["lack"], PINK)
s, u = np.meshgrid(np.linspace(0, 1, 61), np.linspace(-1, 1, 35), indexing="ij")
grid = np.stack([0.03 + 0.62 * s, PEAK + 0.50 + 0.17 * u * (1 - 0.35 * s * (1 - np.abs(u))), 0.05 * np.sin(5 * s) * s], -1).astype(F32)
v, t, n = sheet(grid)
cloth(d, (v, t, n), blend(np.repeat(SKY[None], len(v), 0), WHITE, step(0.012, -0.012, heart(0.25)((v - vec(0.30, PEAK + 0.50, 0)) * vec(1, 1, 0)))), (0.06 + 0.85 * s).reshape(-1))

# Ladder
edge = DEEP
for s in SIDES:
    x0 = LADDER_X + s * 0.27
    way_ = spline([(x0, -0.04, edge + 0.27), (x0, 1.0, edge + 0.19), (x0, DECK, edge + 0.10), (x0, DECK + 0.42, edge + 0.06), (x0, DECK + 0.60, edge - 0.10), (x0, DECK + 0.50, edge - 0.02)], 50)[:44]
    d.put(tube(way_, 0.034, 10), mats["anstrich"], CORAL)
    d.put(egg_mesh(way_[-1], (0.045, 0.045, 0.045), 12, 8), mats["lack"], GOLD)
for i in range(6):
    y = 0.24 + 0.30 * i
    z = edge + 0.27 - 0.17 * y / DECK
    stick(d, (LADDER_X - 0.30, y, z), (LADDER_X + 0.30, y, z), 0.030, "holz", [HONEY, srgb("ecb878")][i % 2], 10)

# Climbing net
foot, lip = vec(NET_X, 0.0, NET_FOOT), vec(NET_X, DECK + 0.02, edge + 0.06)
side = vec(1, 0, 0)
for s in SIDES:
    stick(d, foot + side * s * 0.47 - vec(0, 0.06, 0), lip + side * s * 0.47 + vec(0, 0.10, -0.02), 0.045, "anstrich", GOLD, 12)
stick(d, foot + side * -0.47 + vec(0, 0.05, 0), foot + side * 0.47 + vec(0, 0.05, 0), 0.032, "holz", HONEY, 9)
for i in range(5):
    k = -0.36 + 0.18 * i
    line = np.stack([foot + (lip - foot) * q_ + side * k + vec(0, -0.02, -0.03) * np.sin(np.pi * q_) for q_ in np.linspace(0, 1, 24)])
    d.put(tube(line.astype(F32), 0.017, 7), mats["strick"], [CORAL, GOLD, PINK, SKY, LILAC][i])
for i in range(8):
    q_ = (i + 0.7) / 8.2
    c = foot + (lip - foot) * q_
    s = np.linspace(-0.45, 0.45, 19)
    line = c + side * s[:, None] + vec(0, -0.028, -0.02) * np.cos(s * np.pi / 0.9)[:, None] + vec(0, -0.02, -0.03) * np.sin(np.pi * q_)
    d.put(tube(line.astype(F32), 0.017, 7), mats["strick"], CREAM)
    for k in range(5):
        at = line[int(round((-0.36 + 0.18 * k + 0.45) / 0.05))]
        d.put(egg_mesh(at, (0.032, 0.030, 0.030), 9, 6), mats["strick"], srgb("f6dcb0"))

# Two rails to hang from. Between them there is room for head and hat.
APART = 0.27
x0, x1 = WIDE - 0.05, WIDE + 0.28 + RAIL_LONG + 0.42
for s in (-APART, APART):
    stick(d, (x0, RAIL, RAIL_Z + s), (x1 + 0.12, RAIL, RAIL_Z + s), 0.030, "anstrich", SKY, 12)
    stick(d, (x1, -0.05, RAIL_Z + s), (x1, RAIL + 0.06, RAIL_Z + s), 0.058, "anstrich", striped(WHITE, LILAC, 1, 0.50, 0.1), 14, rows=40)
    d.put(egg_mesh((x1, RAIL + 0.10, RAIL_Z + s), (0.085, 0.085, 0.085), 14, 9), mats["lack"], GOLD)
    d.put(egg_mesh((x1, 0, RAIL_Z + s), (0.12, 0.05, 0.12), 14, 7), mats["fels"], srgb("d9b9a2"))
for i in range(11):
    # Coloured rings where the hands take hold
    a = WIDE + 0.28 + 0.263 * i
    for s in (-APART, APART):
        stick(d, (a - 0.035, RAIL, RAIL_Z + s), (a + 0.035, RAIL, RAIL_Z + s), 0.038, "lack", RAINBOW[i % 6], 10)
for i in range(4):
    stick(d, (x1, 0.32 + 0.36 * i, RAIL_Z - APART - 0.02), (x1, 0.32 + 0.36 * i, RAIL_Z + APART + 0.02), 0.026, "holz", HONEY, 9)

# Pole to slide down, bent to the tower at the top
px, pz = (float(q_) for q_ in POLE)
line = spline([(px, -0.05, pz), (px, 1.2, pz), (px, 2.4, pz), (px, 3.35, pz), (px - 0.10, 3.62, pz), (px - 0.30, 3.70, pz), (WIDE, 3.70, pz)], 70)
d.put(tube(line, 0.034, 14), mats["lack"], srgb("ff5f6d"))
stick(d, (WIDE, 3.70, 0.085), (WIDE, 3.70, DEEP), 0.040, "anstrich", LILAC, 10)
d.put(egg_mesh((px, 0.01, pz), (0.20, 0.05, 0.20), 18, 8), mats["filz"], GOLD)
d.done()

# --- wave slide ---------------------------------------------------------------

d = Ding("Wellenrutsche")
long = (len(CHUTE) - 1) * CHUTE_STEP
u = np.concatenate([[-0.16, -0.06], np.linspace(0, long, 73), [long + 0.05, long + 0.09, long + 0.10]])
y = chute(np.clip(u, 0, long)) - np.concatenate([np.zeros(75), [0.012, 0.05, 0.12]])
g = np.gradient(y, u)
normal = np.stack([g, np.ones_like(g)], 1) / np.hypot(1, g)[:, None]
# Half of the cross section: the smooth bed, the side and the rolled edge
half = [(0.0, 0.0), (0.30, 0.0), (0.48, 0.006), (0.575, 0.030), (0.625, 0.085), (0.645, 0.16), (0.65, 0.215), (0.665, 0.250), (0.695, 0.262), (0.725, 0.245), (0.735, 0.205), (0.725, 0.10), (0.700, -0.02), (0.60, -0.075), (0.30, -0.09)]
section = [(-a_, b_) for a_, b_ in half[:0:-1]] + half
grid = np.stack([np.stack([-WIDE - (u + normal[:, 0] * -b_), y + normal[:, 1] * b_, np.full(len(u), a_)], 1) for a_, b_ in section], 1).astype(F32)
v, t, n = sheet(grid, wrap=True)
middle = np.repeat(grid.mean(1), len(section), 0)
if ((v - middle) * n).sum() < 0:
    t, n = t[:, ::-1], -n
z = np.abs(v[:, 2])
rim_ = step(0.640, 0.655, z)
along = np.repeat(u, len(section))
c = blend(np.repeat(GOLD[None], len(v), 0), srgb("ffdb7d"), 0.6 * step(0.5, 0.0, z))
c = blend(c, CORAL, rim_)
low = np.tile(np.array([b_ for _, b_ in section]), len(u)) < -0.01
c = blend(c, srgb("e08a3c"), 0.8 * low)
d.put((v, t, n), mats["lack"], c)
# Clouds and stars painted on the bed
for i, (s, off, shape, tone, size) in enumerate([(0.55, 0.22, STAR, WHITE, 0.8), (1.15, -0.24, HEART, PINK, 0.8), (1.72, 0.20, WINGS, SKY, 0.95), (2.30, -0.20, STAR, WHITE, 0.9), (2.90, 0.22, HEART, PINK, 0.8), (3.45, -0.18, WINGS, LILAC, 0.95)]):
    w = shape[0] * vec(size, size, 0.12)
    # Flat on the bed: its own up shows uphill and bends with the wave.
    s_ = s - w[:, 1]
    k = np.interp(s_, u, g)
    up = np.stack([-k * -1, np.ones_like(k), 0 * k], 1) / np.hypot(1, k)[:, None]
    p = np.stack([-WIDE - s_, chute(s_), off - w[:, 0]], 1) + up * (w[:, 2:3] + 0.001)
    nrm = np.stack([shape[2][:, 1] * 1.0, shape[2][:, 2], -shape[2][:, 0]], 1)
    e = np.cross(p[shape[1][:, 1]] - p[shape[1][:, 0]], p[shape[1][:, 2]] - p[shape[1][:, 0]])
    tri = shape[1] if (e * nrm[shape[1][:, 0]]).sum() > 0 else shape[1][:, ::-1]
    d.put((p.astype(F32), tri, nrm.astype(F32)), mats["lack"], tone)
# Frames that carry the slide
for s in (0.95, 2.05, 3.05):
    top = float(chute(s)) - 0.10
    for k in SIDES:
        stick(d, (-WIDE - s, -0.05, k * 0.56), (-WIDE - s, top, k * 0.56), 0.048, "anstrich", TEAL, 12)
        d.put(egg_mesh((-WIDE - s, 0, k * 0.56), (0.11, 0.05, 0.11), 12, 6), mats["fels"], srgb("d9b9a2"))
    stick(d, (-WIDE - s, top - 0.03, -0.60), (-WIDE - s, top - 0.03, 0.60), 0.045, "anstrich", TEAL, 10)
    if top > 0.7:
        stick(d, (-WIDE - s, 0.12, -0.56), (-WIDE - s, top - 0.10, 0.56), 0.028, "anstrich", WHITE, 8)
        stick(d, (-WIDE - s, 0.12, 0.56), (-WIDE - s, top - 0.10, -0.56), 0.028, "anstrich", WHITE, 8)
d.done()

# --- sandbox ------------------------------------------------------------------

SANDY, DAMP = srgb("f7dcae"), srgb("c8925a")
d = Ding("Sandkasten")
hx, hz = (float(q_) for q_ in SAND_HALF)
x, z = np.meshgrid(np.linspace(-hx + 0.02, hx - 0.02, 100), np.linspace(-hz + 0.02, hz - 0.02, 76), indexing="ij")
q = np.stack([x, 0 * x, z], -1).astype(F32)
near = np.minimum(hx - np.abs(x), hz - np.abs(z))
flat_ = q.reshape(-1, 3)
q[..., 1] = SAND_TOP + 0.010 * drift(flat_, 2.4, 1.0).reshape(x.shape) + 0.007 * drift(flat_, 7.0, 6.0).reshape(x.shape) + 0.035 * step(0.42, 0.10, near)
corner = np.hypot(x - hx + 0.2, z - hz + 0.15)
q[..., 1] += 0.05 * step(0.75, 0.0, corner) + 0.05 * step(0.70, 0.0, np.hypot(x + hx - 0.2, z - hz + 0.2))
v, t, n = sheet(q)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
c = blend(np.repeat(SANDY[None], len(v), 0), srgb("e6bd84"), flecks(v, 1.6, 4.0)) * (0.80 + 0.20 * step(0.0, 0.30, near.reshape(-1)))[:, None]
d.put((v, t, n), mats["sand"], c)
LOGS = [CORAL, GOLD, MINT, SKY]
for s in SIDES:
    stick(d, (-hx - 0.05, 0.085, s * hz), (hx + 0.05, 0.085, s * hz), 0.115, "holz", grained(HONEY, s), 18, rows=20)
    stick(d, (s * hx, 0.085, -hz - 0.05), (s * hx, 0.085, hz + 0.05), 0.115, "holz", grained(srgb("ecb878"), s), 18, rows=16)
i = 0
for sx in SIDES:
    for sz in SIDES:
        # A seat in every corner
        f = lambda p: np.maximum(np.maximum(np.abs(p[:, 1] - 0.205) - 0.020, (np.abs(p[:, 0] - sx * hx) + np.abs(p[:, 2] - sz * hz)) * 0.7071 - 0.36), np.maximum((sx * p[:, 0] - hx - 0.13), (sz * p[:, 2] - hz - 0.13))) - 0.012
        d.sculpt(f, (vec(sx * hx - 0.62, 0.12, sz * hz - 0.62), vec(sx * hx + 0.62, 0.29, sz * hz + 0.62)), 0.022, 700, mats["anstrich"], LOGS[i], reach=0.05, strength=0.3)
        i += 1
# Parasol at the back, small enough to keep the sand in the sun
px, pz, high, r = hx + 0.27, -hz - 0.25, 2.05, 0.88
stick(d, (px, -0.05, pz), (px, high + 0.24, pz), 0.030, "anstrich", WHITE, 10)
a = np.linspace(0, 2 * np.pi, 97)[:-1]
rows = [np.stack([px + r * s * np.cos(a), high + 0.20 - 0.40 * s**1.9 + 0.012 * np.cos(8 * a) * s, pz + r * s * np.sin(a)], 1) for s in np.linspace(0.02, 1, 11)]
rows.append(rows[-1] - np.stack([0 * a, 0.07 + 0.035 * np.abs(np.sin(4 * a)), 0 * a], 1))
v, t, n = sheet(np.array(rows, F32), wrap=True)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
gore = (np.tile(a, len(rows)) / (2 * np.pi) * 8).astype(int) % 2
c = np.where(gore[:, None] == 0, CORAL[None], CREAM[None])
d.put((v, t, n), mats["zelt"], c)
d.put((v - vec(0, 0.012, 0), t[:, ::-1], -n), mats["zelt"], c * 0.62)
d.put(egg_mesh((px, high + 0.26, pz), (0.05, 0.06, 0.05), 12, 8), mats["lack"], GOLD)
# Bucket that waits beside the sand
bx, bz = -hx - 0.36, 0.55
prof = [(0.0, 0.085), (0.01, 0.105), (0.24, 0.140), (0.25, 0.152), (0.265, 0.150), (0.262, 0.132), (0.21, 0.126), (0.20, 0.02)]
a = np.arange(30) * 2 * np.pi / 30
v, t, n = sheet(np.array([[(bx + r_ * np.cos(q_), y_, bz + r_ * np.sin(q_)) for q_ in a] for y_, r_ in prof], F32), wrap=True)
out = (v - vec(bx, 0, bz)) * vec(1, 0, 1)
if (n[:90] * out[:90]).sum() < 0:
    t, n = t[:, ::-1], -n
d.put((v, t, n), mats["lack"], blend(np.repeat(SKY[None], len(v), 0), SANDY, (np.repeat(np.arange(8), 30) >= 6).astype(F32)))
a = np.linspace(0.15, np.pi - 0.15, 20)
d.put(tube(np.stack([bx + 0.145 * np.cos(a), 0.25 + 0.13 * np.sin(a), 0 * a + bz + 0.03 * np.sin(a)], 1).astype(F32), 0.010, 6), mats["lack"], WHITE)
d.put(moved(STAR, (bx, 0.13, bz + 0.118), turned(-0.12, 0, 0), 0.45), mats["lack"], GOLD)
d.done()

# --- cakes and moulds ---------------------------------------------------------


def raised(plane, tall, taper=0.18, r=0.018):
    """The outline `plane` in x and z, pulled up and a little narrower on top"""

    def f(p):
        w = np.stack([p[:, 0], -p[:, 2], 0 * p[:, 0]], 1)
        a = plane(w) + taper * p[:, 1] + r
        b = np.abs(p[:, 1] - tall / 2) - tall / 2 + r
        return (np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - r) * 0.92

    return f


def fan(p):
    """A scallop, its ribs run together at the front"""
    q = p - vec(0, 0, 0.15)
    a = np.arctan2(q[:, 0], -q[:, 2])
    r = np.hypot(q[:, 0], q[:, 2])
    rib = np.cos(a * 9)
    out = r - 0.315 - 0.014 * rib
    inside = np.maximum(out, (np.abs(a) - 1.02) * np.maximum(r, 0.03))
    hinge = box(p, (0, 0.05, 0.145), (0.075, 0.05, 0.035), 0.02)
    dome = p[:, 1] - 0.05 - 0.125 * np.sqrt(np.clip(np.sin(np.clip(r / 0.33, 0, 1) * np.pi * 0.93), 0, 1)) - 0.011 * rib * step(0.03, 0.15, r)
    return join(np.maximum(np.maximum(inside, dome), -p[:, 1]), np.maximum(hinge, -p[:, 1]), 0.02) * 0.7


def castle(p):
    a, r = np.arctan2(p[:, 2], p[:, 0]), np.hypot(p[:, 0], p[:, 2])
    teeth = 0.030 * step(-0.2, 0.2, np.sin(a * 6))
    low = np.maximum(np.maximum(r - 0.172 + 0.10 * p[:, 1], p[:, 1] - 0.150 - teeth), -p[:, 1])
    pit = np.maximum(r - 0.118, 0.150 - p[:, 1])
    top_ = np.maximum(np.maximum(r - 0.105 + 0.08 * p[:, 1], p[:, 1] - 0.255), -p[:, 1])
    cone = np.maximum((r - (0.342 - p[:, 1]) * 1.05) * 0.68, 0.235 - p[:, 1])
    d_ = np.minimum(np.maximum(low, -pit), np.minimum(top_, cone))
    door = np.maximum(np.minimum(box(p, (0, 0.03, 0.16), (0.032, 0.035, 0.05)), ball(p, (0, 0.066, 0.16), 0.034)), -9)
    return np.maximum(d_, -door) * 0.8


SPINES = [(a_, b_) for row_, (b_, k_) in enumerate([(0.18, 11), (0.50, 11), (0.82, 9), (1.14, 6), (1.45, 3)]) for a_ in np.arange(k_) * 2 * np.pi / k_ + 0.3 * row_]


def hedgehog(p):
    c = vec(0, 0.075, -0.02)
    body = egg(p, c, (0.150, 0.135, 0.165))
    snout = rod(p, (0, 0.075, 0.09), (0, 0.062, 0.195), 0.068, 0.022)
    d_ = join(body, snout, 0.03)
    for a_, b_ in SPINES:
        go = vec(np.cos(a_) * np.cos(b_), np.sin(b_), np.sin(a_) * np.cos(b_))
        if go[2] > 0.55:
            continue
        foot_ = c + go * vec(0.135, 0.118, 0.148)
        d_ = np.minimum(d_, rod(p, foot_, foot_ + unit(go + vec(0, 0, -0.35)) * 0.062, 0.026, 0.007))
    for s in SIDES:
        d_ = join(d_, ball(p, (s * 0.072, 0.145, 0.095), 0.026), 0.010)
    return np.maximum(d_, -p[:, 1]) * 0.85


def ringcake(p):
    a, r = np.arctan2(p[:, 2], p[:, 0]), np.hypot(p[:, 0], p[:, 2])
    flute = 0.012 * np.cos(a * 12 + p[:, 1] * 16)
    ring__ = np.hypot(np.maximum(np.abs(r - 0.108) - 0.018, 0) / 1.0, np.maximum(p[:, 1] - 0.135, 0)) - 0.066 - flute + 0.10 * np.clip(p[:, 1], 0, 0.14)
    core = np.maximum(r - 0.07, p[:, 1] - 0.165)
    return np.maximum(np.minimum(ring__, core), -p[:, 1]) * 0.75


CAKES = [
    (fan, 0.17, CORAL),
    (raised(star(0.215, 5, 0.56), 0.155), 0.17, GOLD),
    (raised(full_heart(0.42), 0.155), 0.17, PINK),
    (castle, 0.34, SKY),
    (hedgehog, 0.24, LEAF),
    (ringcake, 0.23, LILAC),
]


def sandy(v, n):
    c = blend(np.repeat(DAMP[None], len(v), 0), srgb("dcab70"), 0.75 * flecks(v, 9, 3.0))
    return c * (0.80 + 0.20 * step(0.0, 0.07, v[:, 1]))[:, None]


for i, (f, tall, tone) in enumerate(CAKES, 1):
    lo, hi = vec(-0.26, -0.03, -0.26), vec(0.26, tall + 0.05, 0.26)
    d = Ding(f"Sandkuchen{i}")
    d.sculpt(lambda p: f(p) + 0.0022 * drift(p, 60, 1.0), (lo, hi), 0.0085, 3200, mats["sand"], sandy, reach=0.06, strength=1.0)
    if i == 5:
        for s in SIDES:
            d.put(egg_mesh((s * 0.042, 0.105, 0.128), (0.013, 0.013, 0.010), 9, 6), mats["lack"], srgb("3a2a35"))
        d.put(egg_mesh((0, 0.064, 0.217), (0.017, 0.015, 0.013), 10, 7), mats["lack"], srgb("3a2a35"))
    d.done()

    # The mould is a shell around the cake with a broad rim.
    d = Ding(f"Förmchen{i}")
    shell = lambda p: np.minimum(np.maximum(f(p * vec(1, 1, 1)) - 0.015, -p[:, 1] - 0.002), np.maximum(f(p * vec(1, 0, 1) + vec(0, 0.012, 0)) - 0.034, np.abs(p[:, 1] - 0.006) - 0.008))
    d.sculpt(shell, (lo - vec(0.05, 0, 0.05), hi + vec(0.05, 0.03, 0.05)), 0.0095, 2600, mats["lack"], tone, reach=0.05, strength=0.45)
    fill = lambda p: np.maximum(f(p * vec(1, 0, 1) + vec(0, 0.012, 0)) + 0.002, np.abs(p[:, 1] + 0.004) - 0.006)
    d.sculpt(fill, (vec(-0.26, -0.03, -0.26), vec(0.26, 0.03, 0.26)), 0.0085, 420, mats["sand"], DAMP, strength=0.2)
    d.done()

# Shovel, blade down
d = Ding("Schaufel")


def blade(p):
    w = np.interp(p[:, 1], [0.0, 0.05, 0.16, 0.20], [0.030, 0.068, 0.074, 0.030])
    bowl = 0.038 * (p[:, 0] / 0.075) ** 2 + 0.018 * np.sin(np.clip(p[:, 1] / 0.2, 0, 1) * np.pi) * -1
    s = np.maximum(np.abs(p[:, 0]) - w, np.abs(p[:, 1] - 0.10) - 0.10)
    return np.hypot(np.maximum(s + 0.008, 0), np.maximum(np.abs(p[:, 2] - bowl) - 0.004, 0)) * 0.8 - 0.008


d.sculpt(blade, (vec(-0.11, -0.03, -0.06), vec(0.11, 0.24, 0.08)), 0.0075, 1300, mats["lack"], srgb("ff5f6d"), strength=0.3)
stick(d, (0, 0.15, 0.004), (0, 0.43, 0.0), 0.015, "holz", HONEY, 10)
stick(d, (-0.052, 0.435, 0), (0.052, 0.435, 0), 0.019, "lack", GOLD, 10)
d.done()

# --- decorations --------------------------------------------------------------

d = Ding("Zier1")
stick(d, (0, -0.05, 0), (0, 0.25, 0), 0.0065, "holz", HONEY, 7)
s, u = np.meshgrid(np.linspace(0, 1, 9), np.linspace(-1, 1, 5), indexing="ij")
v, t, n = sheet(np.stack([0.006 + 0.15 * s, 0.195 + 0.052 * u * (1 - 0.92 * s), 0.012 * np.sin(5 * s) * s], -1).astype(F32))
cloth(d, (v, t, n), blend(np.repeat(PINK[None], len(v), 0), WHITE, step(0.2, 0.3, np.abs((s.reshape(-1) * 2.4) % 1 - 0.5))), (0.05 + 0.5 * s).reshape(-1))
d.done()


def little_shell(d, at, size, turn, tone):
    a, r = np.meshgrid(np.linspace(-1.05, 1.05, 25), np.linspace(0.02, 1, 9), indexing="ij")
    rib = 0.07 * np.cos(a * 10) * r
    grid = np.stack([r * np.sin(a), 0.42 * np.sin(r * np.pi * 0.86) + rib, 0.55 - r * np.cos(a) * 1.05], -1) * size
    v, t, n = sheet(grid.astype(F32))
    if n[:, 1].mean() < 0:
        t, n = t[:, ::-1], -n
    c = blend(np.repeat(WHITE[None], len(v), 0), tone, step(0.2, 1.0, r.reshape(-1))) * (0.92 + 0.12 * np.cos(a * 10).reshape(-1))[:, None]
    d.put(moved((v, t, n), at, turn), mats["lack"], c)


d = Ding("Zier2")
little_shell(d, (0.0, 0.002, 0.01), 0.070, turned(0, 0.2, 0), ROSE)
little_shell(d, (-0.085, -0.012, 0.03), 0.045, turned(0, 1.1, 0), srgb("ffd9a8"))
little_shell(d, (0.080, -0.012, 0.045), 0.042, turned(0, -1.0, 0), LILAC)
d.done()

d = Ding("Zier3")
petal_heads(d, [(0, 0.03, 0.0), (-0.075, 0.012, 0.035), (0.07, 0.015, 0.045), (0.02, 0.010, -0.07)], [(0, 1, 0.3), (-0.5, 1, 0.5), (0.5, 1, 0.5), (0.1, 1, -0.3)], np.array([0.062, 0.046, 0.043, 0.040]), np.stack([PINK, WHITE, GOLD, LILAC]), open_, 0.05)
leaves(d, [(0.05, 0.0, -0.02), (-0.04, 0.0, -0.03), (0.0, 0.0, 0.06), (-0.09, 0, 0.0)], [(1, 0.25, -0.3), (-0.8, 0.25, -0.6), (0.1, 0.25, 1), (-1, 0.2, 0.3)], np.full(4, 0.075), 0.05)
d.done()

d = Ding("Zier4")
y = np.linspace(-0.03, 0.13, 40)
a = np.arange(14) * 2 * np.pi / 14
v, t, n = sheet(np.array([[(0.019 * np.cos(q_), y_, 0.019 * np.sin(q_)) for q_ in a] for y_ in y], F32), wrap=True)
if ((v * vec(1, 0, 1)) * n).sum() < 0:
    t, n = t[:, ::-1], -n
turns = (np.arctan2(v[:, 2], v[:, 0]) / (2 * np.pi) + v[:, 1] * 16) % 1
d.put((v, t, n), mats["lack"], blend(np.repeat(WHITE[None], len(v), 0), PINK, step(0.25, 0.32, np.abs(turns - 0.5))))
d.put(egg_mesh((0, 0.130, 0), (0.019, 0.006, 0.019), 14, 6), mats["lack"], WHITE)
stick(d, (0, 0.13, 0), (0, 0.152, 0), 0.0028, "lack", srgb("4a3a3a"), 5)
v, t, n = egg_mesh((0, 0, 0), (1, 1, 1), 14, 12)
v = v * vec(0.0165, 0.034, 0.0165) * np.stack([1 - 0.55 * np.clip(v[:, 1], 0, 1), np.ones(len(v)), 1 - 0.55 * np.clip(v[:, 1], 0, 1)], 1) + vec(0, 0.180, 0)
d.put((v.astype(F32), t, n), mats["zauber"], blend(np.repeat(srgb("ff9a3c")[None], len(v), 0), srgb("ffe98a"), step(0.20, 0.155, v[:, 1])))
d.done()

# --- hole and treasures -------------------------------------------------------

d = Ding("Kuhle")
a, r = np.meshgrid(np.arange(36) * 2 * np.pi / 36, np.linspace(0.0, 1, 15), indexing="ij")
wobble = 1 + 0.06 * np.sin(3 * a + 1) + 0.04 * np.sin(5 * a)
y = np.interp(r, [0, 0.45, 0.62, 0.76, 0.90, 1.0], [0.014, 0.022, 0.050, 0.072, 0.040, -0.025])
grid = np.stack([0.30 * r * wobble * np.cos(a), y + 0.006 * np.sin(7 * a) * step(0.5, 0.75, r), 0.30 * r * wobble * np.sin(a)], -1).astype(F32)
v, t, n = sheet(grid.transpose(1, 0, 2), wrap=True)
if n[:, 1].mean() < 0:
    t, n = t[:, ::-1], -n
rr = r.T.reshape(-1)
d.put((v, t, n), mats["sand"], blend(np.repeat((DAMP * 0.62)[None], len(v), 0), srgb("e6bd84"), step(0.35, 0.80, rr)))
d.done()

BRIGHT = srgb("ffce3a")
d = Ding("Schatz1")
coin = plate(lambda p: np.hypot(p[:, 0], p[:, 1]) - 0.066, 0.09, 0.016, 420, 0.005, 0.006)
tilt = turned(-1.0, 0, 0)
d.put(moved(coin, (0, 0, 0), tilt), mats["zauber"], BRIGHT)
d.put(moved(HEART, vec(0, 0, 0.010) @ tilt, tilt, 0.26), mats["lack"], srgb("e79a18"))
d.done()

d = Ding("Schatz2")
a = np.linspace(0, 2 * np.pi, 81)[:-1]
high = 0.036 + 0.050 * np.abs(np.cos(a * 2.5)) ** 1.6
rows = [np.stack([0.060 * k * np.cos(a), y_ * np.ones(80) if np.isscalar(y_) else y_, 0.060 * k * np.sin(a)], 1) for k, y_ in [(1.0, -0.030), (1.02, 0.0), (1.10, high), (1.03, high), (0.95, 0.0), (0.93, -0.030)]]
v, t, n = sheet(np.array(rows, F32), wrap=True)
if ((v * vec(1, 0, 1))[:160] * n[:160]).sum() < 0:
    t, n = t[:, ::-1], -n
d.put((v, t, n), mats["zauber"], BRIGHT)
for k in range(5):
    q_ = k * 2 * np.pi / 5
    d.put(egg_mesh((0.067 * np.cos(q_), 0.092, 0.067 * np.sin(q_)), (0.012, 0.012, 0.012), 9, 6), mats["lack"], [PINK, SKY, MINT, LILAC, CORAL][k])
    d.put(egg_mesh((0.062 * np.cos(q_ + 0.63), -0.008, 0.062 * np.sin(q_ + 0.63)), (0.012, 0.012, 0.012), 9, 6), mats["lack"], [CORAL, LILAC, PINK, SKY, MINT][k])
d.done()

d = Ding("Schatz3")
turn = turned(-1.0, 0, 0)
f = lambda p: np.min([np.hypot(np.hypot(p[:, 0], p[:, 1] - 0.055) - 0.030, p[:, 2]) - 0.0095, rod(p, (0, 0.028, 0), (0, -0.080, 0), 0.0095), box(p, (0.020, -0.066, 0), (0.018, 0.008, 0.007), 0.004), box(p, (0.016, -0.042, 0), (0.014, 0.007, 0.007), 0.004)], 0)
v, t, n = solid(f, (-0.06, -0.10, -0.03), (0.06, 0.11, 0.03), 0.0055, 1100)
d.put(moved((v, t, n), (0, 0, 0), turn), mats["zauber"], srgb("f0b45a"))
d.done()

d = Ding("Schatz4")
v, c, tone = [], [], srgb("ff6fae")
k6 = np.arange(8) * 2 * np.pi / 8
belt, crown_, point = [np.stack([r_ * np.cos(k6 + o_), y_ * np.ones(8), r_ * np.sin(k6 + o_)], 1) for r_, y_, o_ in ((0.062, 0.020, 0.0), (0.036, 0.046, 0.39))] + [vec(0, -0.056, 0)]
for i in range(8):
    j = (i + 1) % 8
    for tri, k_ in [((belt[i], belt[j], point), 0.62 + 0.12 * (i % 3)), ((belt[i], crown_[i], belt[j]), 1.0 + 0.2 * (i % 2)), ((belt[j], crown_[i], crown_[j]), 1.25), ((crown_[i], vec(0, 0.046, 0), crown_[j]), 1.45)]:
        e = np.cross(tri[1] - tri[0], tri[2] - tri[0])
        tri = tri if e @ (sum(tri) / 3) > 0 else (tri[0], tri[2], tri[1])
        v += list(tri)
        c += [tone * k_] * 3
v = np.array(v, F32)
t = np.arange(len(v)).reshape(-1, 3)
n = np.repeat(unit(np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])), 3, 0)
d.put((v, t, n), mats["zauber"], np.array(c, F32))
d.done()

d = Ding("Schatz5")
little_shell(d, (0, -0.040, 0.005), 0.085, turned(0, 0, 0), srgb("8fd8e8"))
v, t, n = egg_mesh((0, 0, 0), (0.080, 0.022, 0.066), 24, 9)
d.put(((v + vec(0, -0.038, 0.012)).astype(F32), t, n), mats["lack"], srgb("ffe3ea"))
d.put(egg_mesh((0, 0.002, 0.046), (0.030, 0.030, 0.030), 20, 14), mats["zauber"], srgb("fff3f8"))
d.done()

d = Ding("Schatz6")
f = lambda p: np.min([rod(p, (-0.055, 0, 0), (0.055, 0, 0), 0.0135)] + [ball(p, (sx * 0.064, sy * 0.017, 0), 0.0215) for sx in SIDES for sy in SIDES], 0)
g_ = lambda p: join(rod(p, (-0.055, 0, 0), (0.055, 0, 0), 0.0135), np.min([ball(p, (sx * 0.064, sy * 0.017, 0), 0.0215) for sx in SIDES for sy in SIDES], 0), 0.012)
v, t, n = solid(g_, (-0.10, -0.05, -0.04), (0.10, 0.05, 0.04), 0.0065, 900)
d.put(moved((v, t, n), (0, 0, 0), turned(-0.9, 0, 0) @ turned(0, 0.35, 0)), mats["papier"], srgb("fff1d2"))
d.done()

# A little bench for the finds, with a round velvet nest for each
d = Ding("Schatzschale")
long = 0.70
for s in SIDES:
    f = lambda p: box(p, (s * 0.52, -0.10, 0), (0.055, 0.13, 0.115), 0.03)
    d.sculpt(f, (vec(s * 0.52 - 0.10, -0.26, -0.16), vec(s * 0.52 + 0.10, 0.07, 0.16)), 0.022, 420, mats["holz"], srgb("c98a4b"))
nest = lambda p: np.min([egg(p, ((i_ - 2.5) * 0.21, 0.105, 0.02), (0.088, 0.045, 0.088)) for i_ in range(6)], 0)
board = lambda p: cut(box(p, (0, 0.045, 0), (long, 0.050, 0.150), 0.03), nest(p), 0.008)
d.sculpt(board, (vec(-long - 0.05, -0.05, -0.20), vec(long + 0.05, 0.14, 0.20)), 0.013, 5200, mats["holz"], lambda v, n: blend(grained(HONEY, 3)(v), srgb("a5285e"), step(0.006, -0.002, np.abs(nest(v)) - 0.004)), reach=0.05, strength=0.5)
back = lambda p: np.maximum(box(p, (0, 0.13, -0.135), (long - 0.01, 0.115, 0.016), 0.014), p[:, 1] - 0.195 - 0.030 * np.cos(p[:, 0] * 2 * np.pi / 0.21 + np.pi)) * 0.9
d.sculpt(back, (vec(-long - 0.05, -0.02, -0.18), vec(long + 0.05, 0.28, -0.09)), 0.012, 2600, mats["anstrich"], PINK, reach=0.05, strength=0.3)
for i in range(6):
    d.put(moved(STAR, ((i - 2.5) * 0.21, 0.165, -0.120), None, 0.30), mats["lack"], GOLD)
d.done()

export(ROOT / "assets/spielplatz/Spielplatz.glb", HERE / "Spielplatz.blend", uv=False)
