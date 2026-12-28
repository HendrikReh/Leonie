"""Small building blocks of the flat: rounded boards, turned wood, books, jars,
pictures and plants. Coordinates are those of the game, in metres. The floor
plan itself is read from src/home.rs, so walls and furniture meet the routes.
"""

import re
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "art/zimmer"), str(ROOT / "art/welt")]
from weich import (  # noqa: F401
    BERRY,
    BLUSH,
    CREAM,
    GOLD,
    INK,
    LILAC,
    MINT,
    PINK,
    ROSE,
    SHELL,
    SIDES,
    SKY,
    WHITE,
    cloth,
    folds,
    grid,
    heart_patch,
    mat,
    pompom,
    shaded,
    star_patch,
    star_reach,
)
from werkzeug import (  # noqa: F401
    F32,
    Ding,
    axes,
    ball,
    blend,
    both,
    box,
    crown,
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
    merge,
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

import weich  # noqa: E402

plain, TRAIT = weich.mat, [""]


def mat(name):
    """A surface. TRAIT is " außen" for parts that neither cast nor catch shadows."""
    return plain(name + TRAIT[0])


weich.mat = mat
OAK, HONEY, WALNUT = srgb("dca06a"), srgb("eebc84"), srgb("9a5f3c")
MILK, SAGE, TEAL = srgb("fff6e8"), srgb("b9d6bd"), srgb("4aa9a6")
RED, CORAL, SUN = srgb("d92c3c"), srgb("ff8e74"), srgb("ffd768")
LEAF = [srgb("3f9450"), srgb("5fb457"), srgb("8ccb5d"), srgb("4aa36a")]
PAINTS = [srgb(c) for c in ("f0628f", "5cc3ad", "ffc24d", "66b0e4", "a98ad8", "f5865f", "f3e3c4", "3f7f9c", "e2475c")]


def patch(d, at, outline, thick, color, name, turn=None):
    """A padded piece of cloth or paper. weich.patch closes it at the origin of
    the outline, so the outline has to lie around it."""
    outline = np.asarray(outline, F32)
    if turn is not None and np.linalg.det(np.asarray(turn, F32)) < 0:
        # A mirrored frame would turn the front to the wall.
        outline, turn = outline * vec(-1, 1, 0)[:2], np.asarray(turn, F32) * np.array([[-1], [1], [1]], F32)
    mid = outline.mean(0)
    move = vec(mid[0], mid[1], 0)
    weich.patch(d, vec(*at) + (move if turn is None else move @ np.asarray(turn, F32)), outline - mid, thick, color, name, turn)


def plan():
    """Constants and walls of src/home.rs"""
    text = (ROOT / "src/home.rs").read_text()
    names = {n: float(v) for n, v in re.findall(r"pub const (\w+): f32 = (-?[\d.]+);", text)}
    rows = re.search(r"pub const WALLS[^=]*= \[(.*?)\];", text, re.S).group(1)
    walls = [tuple(float(names.get(c.strip(), 0) or c) for c in row.split(",")) for row in re.findall(r"\(([^()]+)\)", rows)]
    return names, walls


def rounded(r):
    """Grid lines of a face, denser at the rounded rim"""
    return np.array([-1, -1 + 0.35 * r, -1 + r, 1 - r, 1 - 0.35 * r, 1]) if r < 0.9 else np.linspace(-1, 1, 7)


def brick_shape(size, r=0.018, fine=True):
    """A box with rounded edges, centred at the origin"""
    half = np.asarray(size, F32) / 2
    sharp = r <= 0.0035
    r = min(r, float(half.min()) * 0.98)
    parts = []
    for axis in range(3):
        a, b = (axis + 1) % 3, (axis + 2) % 3
        if sharp:
            # Paper and other small things need no rounded rim.
            for side in SIDES:
                p = np.zeros((4, 3), F32)
                p[:, a], p[:, b], p[:, axis] = np.array([-1, 1, 1, -1]) * half[a], np.array([-1, -1, 1, 1]) * half[b], side * half[axis]
                n = np.zeros((4, 3), F32)
                n[:, axis] = side
                t = np.array([(0, 1, 2), (0, 2, 3)])
                parts.append((p, t if side > 0 else t[:, ::-1], n))
            continue
        lines = []
        for k in (a, b):
            h = half[k]
            lines.append(np.array([-h, -h + r * 0.45, -h + r, h - r, h - r * 0.45, h]) if fine else np.array([-h, -h + r, h - r, h]))
        for side in SIDES:
            u, v = np.meshgrid(*lines, indexing="ij")
            p = np.zeros((*u.shape, 3), F32)
            p[..., a], p[..., b], p[..., axis] = u, v, side * half[axis]
            core = np.clip(p, -(half - r), half - r)
            n = unit((p - core).reshape(-1, 3) + 1e-9)
            q = (core.reshape(-1, 3) + n * r).astype(F32)
            m, k = u.shape
            i = np.arange(m * k).reshape(m, k)
            quads = np.stack([i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]], -1).reshape(-1, 4)
            t = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
            if side < 0:
                t = t[:, ::-1]
            parts.append((q, t, n.astype(F32)))
    return merge(parts)


def moved(shape, at, turn=None):
    v, t, n = shape
    if turn is not None:
        turn = np.asarray(turn, F32)
        v, n = v @ turn, n @ turn
        if np.linalg.det(turn) < 0:
            t = t[:, ::-1]
    return (v + vec(*at)).astype(F32), t, n.astype(F32)


def brick(d, at, size, color, name="anstrich", r=0.018, turn=None, fine=False, floor=0.0):
    """A board. `floor` darkens its lower edge as if it stood on something."""
    shape = moved(brick_shape(size, r, fine), at, turn)
    if floor:
        v = shape[0]
        low = v[:, 1] - v[:, 1].min()
        color = np.asarray(color, F32)[None] * (1 - floor * step(0.22, 0.0, low))[:, None]
    d.put(shape, mat(name), color)


def lathe(d, at, profile, color, name="glasur", sides=28, turn=None, wave=None):
    """Turned wood or thrown clay. `profile` lists radius and height."""
    r, y = np.asarray(profile, F32).T
    a = np.arange(sides) * 2 * np.pi / sides
    reach = r[:, None] * (1 if wave is None else 1 + wave(a)[None])
    p = np.stack([reach * np.sin(a), np.repeat(y[:, None], sides, 1), reach * np.cos(a)], -1)
    v, t, n = sheet(p.astype(F32), wrap=True)
    way = np.repeat(np.stack([np.gradient(y), -np.gradient(r)], 1), sides, 0)
    flat = np.stack([np.tile(np.sin(a), len(r)), np.zeros(len(v)), np.tile(np.cos(a), len(r))], 1)
    if (n * (flat * way[:, :1] + vec(0, 1, 0) * way[:, 1:])).sum() < 0:
        t, n = t[:, ::-1], -n
    color = np.asarray(color, F32)
    if color.ndim == 2:
        color = np.repeat(color, sides, 0)
    d.put(moved((v, t, n), at, turn), mat(name), color)


def disc(d, at, r, color, name="lack", sides=28, thick=0.012):
    lathe(d, at, [(0.001, 0), (r, 0), (r, thick * 0.7), (r * 0.985, thick), (0.001, thick)][::1], color, name, sides)


def cup(d, at, color, size=1.0, inside=srgb("6b3f2b"), handle=0.4):
    s = size
    lathe(d, at, [(0.001, 0.0), (0.030 * s, 0.0), (0.043 * s, 0.02 * s), (0.048 * s, 0.086 * s), (0.044 * s, 0.088 * s), (0.041 * s, 0.070 * s)], color, sides=20)
    disc(d, vec(*at) + vec(0, 0.066 * s, 0), 0.041 * s, inside, sides=16, thick=0.004)
    a = np.linspace(-1.3, 1.3, 9)
    way = vec(np.sin(handle), 0, np.cos(handle))
    line = vec(*at) + way * (0.040 + 0.034 * np.cos(a))[:, None] * s + vec(0, 1, 0) * (0.046 + 0.026 * np.sin(a))[:, None] * s
    d.put(tube(line.astype(F32), 0.008 * s, 7), mat("glasur"), color)


def books(d, at, span, up, rng, room=0.33, depth=0.2, lean=True, facing=(1, 0, 0)):
    """A row of books from `at` over the length of `span`. Spines look to `facing`."""
    span, facing = vec(*span), unit(vec(*facing))
    long = float(np.linalg.norm(span))
    way = span / long
    frame = np.stack([way, vec(0, 1, 0), facing]).astype(F32)
    x = 0.0
    while x < long - 0.05:
        thick = rng.uniform(0.026, 0.062)
        high = room * rng.uniform(0.62, 0.92)
        deep = depth * rng.uniform(0.80, 1.0)
        if x + thick > long:
            break
        tint = PAINTS[rng.integers(0, len(PAINTS))] * rng.uniform(0.82, 1.08)
        tilt = 0.0
        if lean and rng.random() < 0.10 and x + thick + 0.10 < long:
            tilt = rng.uniform(0.10, 0.20)
        c, s = np.cos(tilt), np.sin(tilt)
        turn = np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]], F32) @ frame
        mid = vec(*at) + way * (x + thick / 2 + 0.5 * high * s) + vec(0, up + high / 2 * c + thick / 2 * s, 0) + facing * (deep / 2 - depth / 2)
        d.put(moved(brick_shape((thick, high, deep), 0.008, False), mid, turn), mat("filz"), tint)
        # Pages are seen from above, two stripes from the front.
        d.put(moved(brick_shape((thick * 0.70, 0.006, deep * 0.90), 0.002, False), mid + vec(0, high / 2 * c, 0) - facing * 0.006, turn), mat("papier"), srgb("fff3dc"))
        band = [GOLD, MILK, tint * 0.55][rng.integers(0, 3)]
        for f in (0.30, 0.36) if rng.random() < 0.6 else (-0.05, 0.22):
            d.put(moved(brick_shape((thick * 1.03, 0.014, 0.004), 0.001, False), mid + facing * (deep / 2 + 0.001) + vec(0, high * f, 0), turn), mat("papier"), band)
        x += thick + 0.003 + high * s
    return x


def pile_of_books(d, at, turn, rng, count=4, size=(0.24, 0.18)):
    y = 0.0
    for i in range(count):
        thick = rng.uniform(0.028, 0.050)
        a = turn + rng.normal(0, 0.14)
        frame = turned(0, a, 0)
        tint = PAINTS[rng.integers(0, len(PAINTS))]
        wide, deep = size[0] * rng.uniform(0.85, 1.05), size[1] * rng.uniform(0.85, 1.05)
        d.put(moved(brick_shape((wide, thick, deep), 0.008, False), vec(*at) + vec(0, y + thick / 2, 0), frame), mat("filz"), tint)
        d.put(moved(brick_shape((wide * 0.97, thick * 0.62, deep * 1.005), 0.004, False), vec(*at) + vec(0, y + thick / 2, 0), frame), mat("papier"), srgb("fff3dc"))
        y += thick
    return y


def pot(d, at, r, high, color, name="glasur", band=None):
    k = r
    lathe(d, at, [(0.001, 0), (k * 0.70, 0), (k * 0.78, 0.02), (k * 0.98, high * 0.80), (k * 1.08, high * 0.84), (k * 1.08, high), (k * 0.96, high), (k * 0.92, high * 0.88), (0.001, high * 0.88)], color, name, 26)
    disc(d, vec(*at) + vec(0, high * 0.86, 0), k * 0.93, srgb("5d3b2c"), "wiese", 20, 0.01)
    if band is not None:
        lathe(d, at, [(k * 0.86, high * 0.36), (k * 0.905, high * 0.38), (k * 0.955, high * 0.56), (k * 0.94, high * 0.58)], band, name, 26)


def bushel(d, at, r, count, rng, size=0.12, tints=None, shape=None, fall=0.2, loose=0.12):
    """A round pot plant"""
    at, r = vec(*at), vec(*r)
    centers = np.stack([at, at + r * vec(0.38, 0.22, 0.2), at + r * vec(-0.36, 0.10, 0.25), at + r * vec(0.0, 0.45, -0.25)])
    crown(d, mat("blatt"), centers, np.stack([r * 0.72, r * 0.6, r * 0.6, r * 0.55]), count, tints or LEAF, rng, size, shape or leaf_shape(0.30, 0.22, 0.25, 3), loose=loose, fall=fall)


def big_leaves(d, foot, count, rng, high=0.9, size=0.34, tints=None):
    """Long stems with one broad, folded leaf each"""
    foot = vec(*foot)
    shape, shade_, tip = leaf_shape(0.46, 0.20, 0.42, 6)
    spots, ways, scales = [], [], []
    for i in range(count):
        a = i * 2.4 + rng.uniform(-0.2, 0.2)
        far = high * rng.uniform(0.28, 0.55)
        up = high * rng.uniform(0.55, 1.0)
        out = vec(np.cos(a), 0, np.sin(a))
        top = foot + out * far + vec(0, up, 0)
        d.put(tube(spline([foot, foot + out * far * 0.3 + vec(0, up * 0.6, 0), top], 10), np.linspace(0.011, 0.006, 10), 6), mat("blatt"), srgb("6aa84f"), loose=along(10, 6, 0, 0.10))
        spots.append(top)
        ways.append(out * 0.85 + vec(0, 0.25, 0))
        scales.append(size * rng.uniform(0.75, 1.15))
    tints = tints or LEAF
    tone = np.array([tints[rng.integers(0, len(tints))] for _ in spots]) * rng.uniform(0.9, 1.2, (count, 1))
    ways = np.array(ways, F32)
    # The upper side of every leaf looks to the sky.
    up = unit(ways)
    z = unit(vec(0, 1, 0) - up * up[:, 1:2])
    x = np.cross(up, z)
    strew(d, shape, mat("blatt"), tone, np.array(spots, F32), np.stack([x, up, z], 1).astype(F32), np.array(scales), shade_ * 1.05, loose=0.10, tip=tip * 0.5)


def trailing(d, at, count, rng, long=0.7, spread=0.16):
    """Tendrils that hang from a pot"""
    shape, shade_, tip = leaf_shape(0.42, 0.22, 0.2, 2)
    spots, ways, loose = [], [], []
    for i in range(count):
        a = i * 2.4
        reach = spread * rng.uniform(0.8, 1.25)
        down = long * rng.uniform(0.45, 1.0)
        line = spline([vec(*at), vec(*at) + vec(np.cos(a) * reach, 0.05, np.sin(a) * reach), vec(*at) + vec(np.cos(a) * reach * 1.15, -down * 0.5, np.sin(a) * reach * 1.15), vec(*at) + vec(np.cos(a + 0.3) * reach * 1.1, -down, np.sin(a + 0.3) * reach * 1.1)], 14)
        d.put(tube(line, 0.0045, 5), mat("blatt"), LEAF[0], loose=along(14, 5, 0, 0.4))
        for k in range(2, 14):
            for s in SIDES:
                spots.append(line[k])
                ways.append(unit(vec(np.cos(a + s * 1.2), -0.5, np.sin(a + s * 1.2))))
                loose.append(k / 14 * 0.4)
    m = len(spots)
    tone = np.array([LEAF[i] for i in rng.integers(0, len(LEAF), m)]) * rng.uniform(0.85, 1.25, (m, 1))
    strew(d, shape, mat("blatt"), tone, np.array(spots, F32), axes(np.array(ways), rng.uniform(-0.5, 0.5, m)), rng.uniform(0.05, 0.085, m), shade_, loose=np.array(loose), tip=tip)


def bunch(d, at, count, rng, high=0.24, size=0.052, tints=None, spread=0.09):
    """Cut flowers in a vase"""
    flower = flower_shape(5, 0.35, 0.42, 2, bead=(8, 5))
    shape, shade_, tip = leaf_shape(0.24, 0.25, 0.2, 2)
    tints = tints or [srgb("ff7fa8"), srgb("fff4e4"), srgb("ffd05e"), srgb("b99cf5"), srgb("ff8f6b")]
    spots, ways = [], []
    for i in range(count):
        a = i * 2.4
        far = spread * np.sqrt((i + 0.5) / count)
        top = vec(*at) + vec(np.cos(a) * far, high * rng.uniform(0.75, 1.05), np.sin(a) * far)
        d.put(tube(spline([vec(*at), (vec(*at) + top) / 2 + vec(0, 0.02, 0), top], 6), 0.0036, 5), mat("blatt"), LEAF[1])
        spots.append(top)
        ways.append(unit(top - vec(*at) + vec(0, 0.02, 0)))
    ways = np.array(ways, F32)
    strew(d, flower[0], mat("blüte"), np.array([tints[i % len(tints)] for i in range(count)]), np.array(spots, F32), axes(ways, np.arange(count) * 1.7), size * rng.uniform(0.8, 1.2, count), flower[1], flower[2], loose=0.10)
    m = count * 2
    a = rng.uniform(0, 6.28, m)
    strew(d, shape, mat("blatt"), np.array([LEAF[i % 4] for i in range(m)]), vec(*at) + np.stack([0.02 * np.cos(a), rng.uniform(0.1, 0.6, m) * high, 0.02 * np.sin(a)], 1), axes(np.stack([np.cos(a), 0.9 + 0 * a, np.sin(a)], 1), a), high * 0.45, shade_, loose=0.08, tip=tip)


def picture(d, at, size, frame, paint_, turn, rim=0.035, tint=OAK):
    """A frame with `paint_(put)` for the layers inside. The rows of `turn` are
    its right, up and front."""
    w, h = size
    at = vec(*at)
    for sx, sy, a, b in [(0, 1, w + 2 * rim, rim), (0, -1, w + 2 * rim, rim), (1, 0, rim, h), (-1, 0, rim, h)]:
        brick(d, at + vec(sx * (w + rim) / 2, sy * (h + rim) / 2, 0.012) @ turn, (a, b, 0.034), tint, frame, 0.012, turn)
    brick(d, at, (w, h, 0.012), MILK, "papier", 0.002, turn)

    def put(points, color, level=1, name="papier"):
        """A flat piece of paper, given by its outline"""
        p = np.asarray(points, F32)
        mid = p.mean(0)
        k = len(p)
        v = np.concatenate([p, mid[None]])
        v = np.concatenate([v, np.full((k + 1, 1), 0.007 + 0.0035 * level)], 1)
        i = np.arange(k)
        t = np.stack([np.full(k, k), i, (i + 1) % k], 1)
        area = (p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1]).sum()
        if area < 0:
            t = t[:, ::-1]
        d.put(moved((v.astype(F32), t, np.tile(vec(0, 0, 1), (k + 1, 1))), at, turn), mat(name), color)

    paint_(put)


def ellipse(cx, cy, rx, ry, n=20, a0=0.0, a1=2 * np.pi):
    a = np.linspace(a0, a1, n, endpoint=a1 - a0 < 6.28)
    return np.stack([cx + rx * np.cos(a), cy + ry * np.sin(a)], 1)


def heart_line(cx, cy, s, n=26):
    a = np.arange(n) * 2 * np.pi / n
    return np.stack([cx + s * 0.5 * np.sin(a) ** 3, cy + s * (0.03125 * (13 * np.cos(a) - 5 * np.cos(2 * a) - 2 * np.cos(3 * a) - np.cos(4 * a)) + 0.04)], 1)


def star_line(cx, cy, r, spin=0.0, n=40):
    a = np.arange(n) * 2 * np.pi / n
    return np.stack([cx + r * star_reach(a) * np.sin(a + spin), cy + r * star_reach(a) * np.cos(a + spin)], 1)


def rim(path, d, r, color, name="samt", sides=8):
    d.put(tube(np.asarray(path, F32), r, sides), mat(name), color)


def woven(d, at, r, high, color, rng=None, rows=9, posts=22, oval=1.0):
    """A basket of willow around an oval"""
    at = vec(*at)
    a = np.linspace(0, 2 * np.pi, posts * 4 + 1)
    for j in range(rows):
        f = (j + 0.5) / rows
        out = r * (0.82 + 0.20 * f) + 0.010 * np.cos(a * posts / 2 + np.pi * (j % 2))
        p = np.stack([np.cos(a) * out, np.full(len(a), f * high), np.sin(a) * out * oval], 1)
        d.put(tube((p + at).astype(F32), high / rows * 0.62, 6), mat("holz"), np.asarray(color, F32) * (0.80 + 0.28 * f) * (1.0 if j % 2 else 0.90))
    out = r * 1.03
    for k in range(2):
        p = np.stack([np.cos(a) * (out + 0.008 * np.cos(a * 14 + k * np.pi)), high + 0.010 * np.sin(a * 14 + k * np.pi), np.sin(a) * (out + 0.008 * np.cos(a * 14 + k * np.pi)) * oval], 1)
        d.put(tube((p + at).astype(F32), 0.014, 7), mat("holz"), np.asarray(color, F32) * 1.12)
    disc(d, at + vec(0, 0.01, 0), r * 0.84, np.asarray(color, F32) * 0.55, "holz", 24, 0.01)


def cushion(d, at, size, color, turn, name="leinen", puff=1.0, piping=None, seed=0.0):
    """A stuffed pillow; `size` is width, height and thickness"""
    w, h, t_ = np.asarray(size, F32) / 2
    n = 15
    a = np.linspace(-1, 1, n)
    x, y = np.meshgrid(np.sign(a) * np.abs(a) ** 0.8, np.sign(a) * np.abs(a) ** 0.8, indexing="ij")
    pull = 1 - 0.09 * (1 - x**2) * np.abs(y) ** 3 - 0.0 * x
    pull2 = 1 - 0.09 * (1 - y**2) * np.abs(x) ** 3
    thick = ((1 - x**4) * (1 - y**4)) ** 0.42 * puff
    parts = []
    for s in SIDES:
        p = np.stack([x * w * pull2, y * h * pull, s * t_ * thick], -1)
        p[..., 2] += 0.02 * t_ * np.sin(x * 5 + seed) * thick
        v, tt, nn = sheet(p.astype(F32))
        if (nn[:, 2].mean()) * s < 0:
            tt, nn = tt[:, ::-1], -nn
        parts.append((v, tt, nn))
    shape = moved(merge(parts), at, turn)
    c = np.asarray(color, F32)
    if callable(color):
        raise TypeError("cushions take plain colours")
    edge = np.concatenate([(np.maximum(np.abs(x), np.abs(y)) ** 6).ravel()] * 2)
    d.put(shape, mat(name), c[None] * (1.04 - 0.26 * edge)[:, None])
    if piping is not None:
        b = np.concatenate([np.stack([a[:-1], -np.ones(n - 1)], 1), np.stack([np.ones(n - 1), a[:-1]], 1), np.stack([a[:0:-1], np.ones(n - 1)], 1), np.stack([-np.ones(n - 1), a[:0:-1]], 1)])
        q = np.sign(b) * np.abs(b) ** 0.8
        p = np.stack([q[:, 0] * w * (1 - 0.09 * (1 - q[:, 1] ** 2) * np.abs(q[:, 0]) ** 3), q[:, 1] * h * (1 - 0.09 * (1 - q[:, 0] ** 2) * np.abs(q[:, 1]) ** 3), 0 * q[:, 0]], 1)
        p = np.concatenate([p, p[:1]])
        d.put(tube(((p @ turn) + vec(*at)).astype(F32), 0.010, 6), mat("samt"), piping)


def along(n, sides, a, b):
    """Wind weights of a tube whose far end moves"""
    return np.concatenate([np.repeat(np.linspace(a, b, n), sides), [a, b]])


def look_to(n, up=(0, 1, 0)):
    """Rows right, up and front of something that faces `n`"""
    n = unit(vec(*n))
    x = unit(np.cross(vec(*up), n))
    return np.stack([x, np.cross(n, x), n]).astype(F32)


EAST, WEST, SOUTH, NORTH = look_to((1, 0, 0)), look_to((-1, 0, 0)), look_to((0, 0, 1)), look_to((0, 0, -1))
