"""The chest in the bedroom with all parts to build with, and the picture cards.
Rebuild with Blender -b --factory-startup --python art/bausteine/build.py

The order of the parts, their sizes and the six pictures come from src/bricks.rs
and src/bricks/cards.rs. Every part stands on its origin, its long side runs
along x. Six cubes spell LEONIE, a turn of the first three spells INA.
"""

import re
import sys
from pathlib import Path

import bpy
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent / "welt"))
from werkzeug import (  # noqa: E402
    F32,
    Ding,
    around,
    blend,
    box,
    cut,
    egg_mesh,
    export,
    fresh,
    heart_field,
    join,
    merge,
    paint,
    rod,
    sheet,
    solid,
    spline,
    srgb,
    step,
    tube,
    turned,
    vec,
)

U = 0.4
code = (ROOT / "src/bricks.rs").read_text()
SET = re.findall(r"\b(Cube|Beam|Pillar|Arch|Roof|Flag)\b", re.search(r"pub const SET.*?= \[(.*?)\];", code, re.S)[1])
assert len(SET) == 24 and f"pub const U: f32 = {U};" in code

fresh()
rng = np.random.default_rng(24)
KINDS = {"holz": 0.55, "quer": 0.55, "anstrich": 0.42, "lack": 0.24, "filz": 0.95, "papier": 0.72, "gardine": 0.94, "zauber": 0.3}
mats = {name: paint(name, roughness=rough) for name, rough in KINDS.items()}
PINK, ROSE, GOLD, MINT = srgb("f0588c"), srgb("ffa9c6"), srgb("ffc445"), srgb("5fcfb0")
SKY, LILAC, CREAM, WHITE = srgb("6db9f2"), srgb("b79df0"), srgb("fff0d6"), srgb("fffaf0")
HONEY, OAK, BARK, NIGHT = srgb("e2a862"), srgb("c98a4b"), srgb("8f5a34"), srgb("37306b")
CORAL, LEAF = srgb("ff7d63"), srgb("7fc65b")
RAINBOW = [CORAL, GOLD, LEAF, SKY, LILAC]
WORN = srgb("ffe3bd")
QUARTER = np.pi / 2


# --- small helpers ------------------------------------------------------------


def moved(shape, at=(0, 0, 0), turn=None):
    v, t, n = shape
    if turn is not None:
        v, n = v @ np.asarray(turn, F32), n @ np.asarray(turn, F32)
    return (v + vec(*at)).astype(F32), t, n.astype(F32)


def flat(plane, thick, r):
    """A plate with the outline `plane` and round edges, its back at z = 0"""

    def field(p):
        a, b = plane(p) + r, np.abs(p[:, 2] - thick / 2) - thick / 2 + r
        return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - r

    return field


def plate(plane, half, thick, count, r=0.004, cell=0.006):
    return solid(flat(plane, thick, r), (-half, -half, -0.012), (half, half, thick + 0.012), cell, count)


def arc(cx, cy, rx, ry, start, end, n=30):
    a = np.radians(np.linspace(start, end, n))
    return np.stack([cx + rx * np.cos(a), cy + ry * np.sin(a)], 1)


def stroke_distance(p, stroke):
    a, b = stroke[:-1], stroke[1:]
    q = p[:, None, :2] - a[None]
    ab = (b - a)[None]
    t = np.clip((q * ab).sum(-1) / np.maximum((ab**2).sum(-1), 1e-9), 0, 1)
    return np.sqrt(((q - ab * t[..., None]) ** 2).sum(-1).min(1))


def pen(strokes, wide):
    lines = [np.asarray(s, F32) for s in strokes]
    return lambda p: np.min([stroke_distance(p, s) for s in lines], 0) - wide


# Capitals in a field from -1 to 1, drawn with round strokes like the title
LETTERS = {
    "L": [[(-0.50, 0.85), (-0.50, -0.85), (0.58, -0.85)]],
    "E": [[(0.55, 0.85), (-0.50, 0.85), (-0.50, -0.85), (0.58, -0.85)], [(-0.50, 0.02), (0.38, 0.02)]],
    "O": [arc(0, 0, 0.74, 0.88, 0, 360, 44)],
    "N": [[(-0.60, -0.85), (-0.60, 0.85), (0.60, -0.85), (0.60, 0.85)]],
    "I": [[(0, 0.85), (0, -0.85)], [(-0.38, 0.85), (0.38, 0.85)], [(-0.38, -0.85), (0.38, -0.85)]],
    "A": [[(-0.68, -0.85), (0, 0.88), (0.68, -0.85)], [(-0.42, -0.25), (0.42, -0.25)]],
}


def letter(name, size):
    return pen([np.asarray(s, F32) * size for s in LETTERS[name]], 0.21 * size)


def heart(size):
    return lambda p: heart_field(p * vec(1, 1, 0), (0, 0, 0), size, 1e-3) / 0.55 - 0.002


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


def moon(r):
    return lambda p: np.maximum(np.hypot(p[:, 0], p[:, 1]) - r, 0.80 * r - np.hypot(p[:, 0] - 0.46 * r, p[:, 1] - 0.18 * r))


def bloom(r):
    spots = [vec(np.sin(a), np.cos(a), 0) * 0.56 * r for a in np.arange(5) * 2 * np.pi / 5]
    return lambda p: np.min([np.hypot(p[:, 0] - s[0], p[:, 1] - s[1]) for s in spots], 0) - 0.40 * r


def wings(r):
    def field(p):
        x, y = np.abs(p[:, 0]), p[:, 1]
        upper = np.hypot((x - 0.50 * r) / 1.0, (y - 0.30 * r) / 0.88) - 0.47 * r
        lower = np.hypot(x - 0.38 * r, y + 0.42 * r) - 0.33 * r
        body = stroke_distance(np.stack([x, y], 1), np.array([[0, -0.5], [0, 0.55]], F32) * r) - 0.09 * r
        return np.minimum(np.minimum(upper, lower), body)

    return field


def square(half, r):
    def field(p):
        q = np.abs(p[:, :2]) - (half - r)
        return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - r

    return field


def painted(color, half, soft=0.012):
    """Enamel that is worn off along the edges, so that the wood looks through"""

    def tint(v, n):
        middle = vec(0, half[1], 0)
        q = vec(*half) - np.abs(v - middle)
        near = np.sort(q, 1)
        edge = near[:, 1]
        tone = blend(np.repeat(color[None], len(v), 0), np.minimum(color * 1.16 + 0.03, 1), step(0.0, 2 * half[1], v[:, 1]))
        return blend(tone, WORN, 0.62 * step(0.034, 0.034 - soft, edge))

    return tint


def block(d, half, mat, color, r=0.034, cell=0.014, count=900):
    """A rounded piece of wood, `half` its size, that stands on the floor"""
    half = np.asarray(half, F32)
    f = lambda p: box(p, (0, half[1], 0), half, r)
    pad = 0.03
    tint = color if callable(color) else painted(color, half)
    return d.sculpt(f, (-half * vec(1, 0, 1) - pad, half * vec(1, 2, 1) + pad), cell, count, mats[mat], tint, strength=0.25)


# --- the parts ----------------------------------------------------------------

SKINS = [(ROSE, PINK), (GOLD, CORAL), (MINT, NIGHT), (PINK, srgb("d02a63")), (SKY, NIGHT), (LILAC, srgb("6a4bc0")), (CORAL, srgb("d2432f")), (LEAF, srgb("3f8a43"))]
FRONTS = ["L", "E", "O", "N", "I", "E", heart(0.235), star(0.125)]
SIDES = ["I", "N", "A", heart(0.21), star(0.115), bloom(0.115), wings(0.125), moon(0.105)]
BACKS = [moon(0.105), bloom(0.115), star(0.115), wings(0.125), heart(0.21), star(0.115), "L", "I"]
LEFTS = [heart(0.21), star(0.115), wings(0.125), moon(0.105), bloom(0.115), heart(0.21), star(0.115), bloom(0.115)]

panel = plate(square(0.138, 0.040), 0.16, 0.010, 260)
badges = {}


def badge(motif):
    """Letters and pictures on the sides of the cubes, each meshed only once"""
    key = motif if isinstance(motif, str) else id(motif)
    if key not in badges:
        plane = letter(motif, 0.098) if isinstance(motif, str) else motif
        badges[key] = plate(plane, 0.155, 0.013, 620, 0.005)
    return badges[key]


def cube(name, k):
    d = Ding(name)
    body, ink = SKINS[k]
    block(d, (0.196, 0.199, 0.196), "holz", body)
    for quarter, motif in enumerate([FRONTS[k], SIDES[k], BACKS[k], LEFTS[k]]):
        turn = turned(0, quarter * QUARTER, 0)
        out = vec(0, 0, 1) @ turn
        middle = vec(0, 0.2, 0)
        d.put(moved(panel, middle + out * 0.189, turn), mats["anstrich"], CREAM)
        d.put(moved(badge(motif), middle + out * 0.194, turn), mats["lack"], ink)
    d.put(moved(panel, (0, 0.3895, 0), turned(-QUARTER, 0, 0)), mats["anstrich"], CREAM)
    return d


def beam(name, k):
    d = Ding(name)
    tone = [PINK, MINT, GOLD, SKY, LILAC][k]
    half = vec(1.5 * U - 0.004, U / 4 - 0.001, U / 2 - 0.004)

    def grain(v, n):
        long = HONEY * (1 + 0.10 * np.sin(v[:, 2] * 34 + 3 * np.sin(v[:, 0] * 5 + k))[:, None])
        near = np.sort(half - np.abs(v - vec(0, half[1], 0)), 1)[:, 1]
        return blend(np.clip(long, 0, 1), WORN, 0.45 * step(0.034, 0.018, near))

    block(d, half - vec(0.006, 0.003, 0.003), "holz", grain, 0.026, count=700)
    # Both ends have been dipped into paint.
    for s in (-1, 1):
        f = lambda p: box(p, (s * (half[0] - 0.075), half[1], 0), (0.075, half[1], half[2] + 0.002), 0.026)
        c = vec(s * (half[0] - 0.075), half[1], 0)
        d.sculpt(f, (c - vec(0.10, 0.12, 0.22), c + vec(0.10, 0.12, 0.23)), 0.012, 420, mats["anstrich"], np.minimum(tone * 1.04, 1), strength=0.2)
    dot = plate(heart(0.125) if k % 2 == 0 else star(0.066), 0.08, 0.012, 260, 0.004)
    for side in (0, np.pi):
        turn = turned(0, side, 0)
        for x in (-0.26, 0, 0.26):
            d.put(moved(dot, vec(x, half[1], 0) + vec(0, 0, 0.190) @ turn, turn), mats["lack"], tone if x else CREAM)
    return d


def lathe(profile, n=28):
    """Turned on the lathe from (height, radius) pairs"""
    a = np.arange(n) * 2 * np.pi / n
    rows = np.array([[(r * np.cos(x), y, r * np.sin(x)) for x in a] for y, r in profile], F32)
    v, t, normal = sheet(rows, wrap=True)
    centre = v * vec(1, 0, 1)
    if (normal * centre).sum() < 0:
        t, normal = t[:, ::-1], -normal
    return v, t, normal


def pillar(name, k):
    d = Ding(name)
    tone, ring_ = [(PINK, GOLD), (SKY, WHITE), (LILAC, GOLD), (MINT, WHITE)][k]
    for y in (0.045, 0.755):
        f = lambda p: box(p, (0, y, 0), (0.194, 0.0445, 0.194), 0.022)
        d.sculpt(f, ((-0.22, y - 0.07, -0.22), (0.22, y + 0.07, 0.22)), 0.013, 460, mats["anstrich"], lambda v, n: blend(np.repeat(tone[None], len(v), 0), WORN, 0.55 * step(0.030, 0.010, np.sort(vec(0.194, 0.0445, 0.194) - np.abs(v - vec(0, y, 0)), 1)[:, 1])), strength=0.2)
    y = np.linspace(0.07, 0.73, 26)
    u = (y - 0.07) / 0.66
    shaft = 0.138 + 0.012 * np.sin(np.pi * u) + 0.030 * (step(0.10, 0.0, u) + step(0.90, 1.0, u))
    v, t, n = lathe(list(zip(y, shaft)))
    # Painted stripes wind around the wood like on a sugar stick.
    turn = np.arctan2(v[:, 2], v[:, 0]) / (2 * np.pi) * 3 + v[:, 1] * 3.3
    body = blend(np.repeat(WHITE[None], len(v), 0), np.minimum(tone * 0.5 + 0.52, 1), step(0.30, 0.42, np.abs((turn % 1) - 0.5) * 1.6))
    d.put((v, t, n), mats["anstrich"], body * (0.80 + 0.20 * step(0.0, 0.10, np.minimum(u.repeat(28), 1 - u.repeat(28))))[:, None])
    for h in (0.115, 0.685):
        a = np.linspace(0, 2 * np.pi, 33)
        d.put(tube(np.stack([0.160 * np.cos(a), 0 * a + h, 0.160 * np.sin(a)], 1).astype(F32), 0.018, 8), mats["lack"], ring_)
    return d


def arch(name, k):
    d = Ding(name)
    half = vec(2 * U - 0.004, U - 0.001, U / 2 - 0.004)
    foot = 0.15

    def body(p):
        hole = np.where(p[:, 1] > foot, np.hypot(p[:, 0], p[:, 1] - foot), np.abs(p[:, 0])) - 0.392
        return cut(box(p, (0, half[1], 0), half, 0.034), -(-hole), 0.03)

    base = [CREAM, np.minimum(ROSE * 0.55 + 0.45, 1)][k]

    def tint(v, n):
        near = np.sort(half - np.abs(v - vec(0, half[1], 0)), 1)[:, 1]
        inner = np.where(v[:, 1] > foot, np.hypot(v[:, 0], v[:, 1] - foot), np.abs(v[:, 0])) < 0.41
        c = blend(np.repeat(base[None], len(v), 0), WORN * vec(1, 0.94, 0.84), 0.75 * step(0.034, 0.020, near))
        return blend(c, HONEY, 0.75 * inner)

    d.sculpt(body, ((-0.84, -0.03, -0.23), (0.84, 0.83, 0.23)), 0.014, 2600, mats["holz"], tint, strength=0.3)
    # The rainbow runs over the arch and down both legs, on the front and the back.
    way = [(1, y) for y in (0.012, 0.08)] + [(np.cos(a), a) for a in np.linspace(0, np.pi, 34)] + [(-1, y) for y in (0.08, 0.012)]
    colors = RAINBOW if k == 0 else [PINK, WHITE, ROSE, WHITE, LILAC]
    for i, c in enumerate(colors):
        lo, hi = 0.408 + 0.056 * i, 0.408 + 0.056 * (i + 1) - 0.004
        rows = []
        for r, z in [(lo, 0.0), (lo + 0.004, 0.009), (lo + 0.014, 0.012), (hi - 0.014, 0.012), (hi - 0.004, 0.009), (hi, 0.0)]:
            line = []
            for j, (cx, a) in enumerate(way):
                if j < 2 or j >= len(way) - 2:
                    line.append((cx * r, a, z))
                else:
                    line.append((r * np.cos(a), foot + min(r * np.sin(a), 0.772 - foot), z))
            rows.append(line)
        band = sheet(np.array(rows, F32))
        for side in (0, np.pi):
            turn = turned(0, side, 0)
            v, t, n = moved(band, vec(0, 0, half[2] - 0.003) @ turn, turn)
            out = vec(0, 0, 1) @ turn
            if (n @ out).sum() < 0:
                t, n = t[:, ::-1], -n
            d.put((v, t, n), mats["anstrich"], c)
    return d


def roof(name, k):
    d = Ding(name)
    tone = [CORAL, PINK, SKY, MINT][k]
    slope = np.sqrt(0.5)

    def wedge(p, inset=0.022):
        a = (np.abs(p[:, 0]) + p[:, 1] - U) * slope + inset
        b, c = -p[:, 1], np.abs(p[:, 2]) - 0.180
        q = np.stack([a, b, c], 1) + 0.016
        return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - 0.016

    d.sculpt(wedge, ((-0.43, -0.03, -0.23), (0.43, 0.43, 0.23)), 0.013, 900, mats["holz"], np.minimum(CREAM, 1), strength=0.3)
    # Rows of round shingles
    shingles, tones = [], []
    for s in (-1, 1):
        down = vec(s * slope, -slope, 0)
        out = vec(s * slope, slope, 0)
        for row in range(5):
            at = vec(0, U - 0.004, 0) + down * (0.535 - 0.112 * row)
            n = 4 if row % 2 == 0 else 5
            for i in range(n):
                z = (i - (n - 1) / 2) * 0.098
                wide = 0.050 if abs(z) < 0.17 else 0.030
                z = np.clip(z, -0.166, 0.166)
                shape = egg_mesh((0, 0, 0), (wide, 0.072, 0.013), 12, 7)
                frame = np.stack([np.cross(-down, out), -down, out])
                tilt = turned(-0.10, 0, 0)
                shingles.append(moved(shape, at - down * 0.045 - out * 0.010 + vec(0, 0, z), np.asarray(tilt) @ frame))
                own = tone * (0.90 + 0.16 * rng.random()) * (1 + 0.05 * (row % 2))
                tones.append(np.repeat(np.clip(own, 0, 1)[None], len(shape[0]), 0))
    d.put(merge(shingles), mats["anstrich"], np.concatenate(tones))
    d.put(tube(np.array([(0, U - 0.012, z) for z in np.linspace(-0.188, 0.188, 6)], F32), 0.022, 10), mats["lack"], np.minimum(tone * 0.75, 1))
    window = plate(lambda p: np.hypot(p[:, 0], p[:, 1]) - 0.082, 0.10, 0.012, 240)
    love = badge(heart(0.115)) if k % 2 == 0 else badge(star(0.062))
    for side in (0, np.pi):
        turn = turned(0, side, 0)
        d.put(moved(window, vec(0, 0.150, 0) + vec(0, 0, 0.176) @ turn, turn), mats["anstrich"], tone)
        d.put(moved(love, vec(0, 0.150, 0) + vec(0, 0, 0.181) @ turn, turn), mats["lack"], WHITE)
        # A strip of trim along both slopes
        for s in (-1, 1):
            line = np.stack([s * np.linspace(0.355, 0.012, 8), np.linspace(0.022, 0.362, 8), np.full(8, 0.186)], 1).astype(F32)
            d.put(tube(line @ np.asarray(turn, F32), 0.013, 8), mats["anstrich"], WHITE)
    return d


def flag(name):
    d = Ding(name)
    d.put(lathe([(0, 0.002), (0.0, 0.165), (0.012, 0.178), (0.05, 0.178), (0.068, 0.165), (0.074, 0.10), (0.105, 0.052), (0.13, 0.036), (0.135, 0.002)]), mats["anstrich"], PINK)
    d.put(tube(np.array([(0, y, 0) for y in np.linspace(0.10, 0.85, 8)], F32), 0.018, 10), mats["holz"], HONEY)
    d.put(egg_mesh((0, 0.868, 0), (0.034, 0.034, 0.034), 14, 9), mats["lack"], GOLD)
    # The cloth hangs from the stick, its far end is loose.
    u, w = np.linspace(0, 1, 15), np.linspace(-1, 1, 7)
    high = 0.155 * (1 - 0.80 * u**1.4)
    grid = np.array([[(0.016 + 0.43 * a, 0.675 + h * b, 0.030 * np.sin(a * 6.5) * a**0.6) for b in w] for a, h in zip(u, high)], F32)
    for s in (1, -1):
        v, t, n = sheet(grid + vec(0, 0, 0.002 * s))
        if n[:, 2].mean() * s < 0:
            t, n = t[:, ::-1], -n
        band = np.abs(np.tile(w, 15))
        c = blend(np.repeat(ROSE[None], len(v), 0), WHITE, step(0.66, 0.74, band))
        d.put((v, t, n), mats["gardine"], c, loose=0.85 * np.repeat(u, 7) ** 1.3)
        love = badge(heart(0.115))
        turn = turned(0, 0 if s > 0 else np.pi, 0)
        d.put(moved(love, vec(0.125, 0.675, 0.010) + vec(0, 0, 0.004) @ turn, turn), mats["lack"], PINK, loose=0.10)
    return d


MODELS = {"Cube": ("Wuerfel", cube), "Beam": ("Balken", beam), "Pillar": ("Saeule", pillar), "Arch": ("Bogen", arch), "Roof": ("Dach", roof)}
parts = []
count = dict.fromkeys(SET, 0)
for kind in SET:
    k = count[kind]
    count[kind] += 1
    d = flag("Fahne") if kind == "Flag" else MODELS[kind][1](f"{MODELS[kind][0]}{k + 1}", k)
    parts.append(d.done())

# --- the chest ------------------------------------------------------------------

W, D, H = 0.65, 0.40, 0.60  # half width, half depth, height of the box
HINGE = vec(0, 0.60, -0.37)
source = (ROOT / "src/bricks/show.rs").read_text()
assert "const HINGE: Vec3 = vec3(0., 0.60, -0.37);" in source


def board(d, lo, hi, tone, mat="holz", r=0.014, count=260):
    lo, hi = vec(*lo), vec(*hi)
    c, half = (lo + hi) / 2, (hi - lo) / 2
    long = int(np.argmax(half))
    seed = rng.uniform(0, 9)

    def tint(v, n):
        q = [i for i in range(3) if i != long]
        wave = np.sin(v[:, q[0]] * 41 + 2 * np.sin(v[:, long] * 6 + seed)) * 0.5 + np.sin(v[:, q[1]] * 53 + seed) * 0.5
        return np.clip(tone * (1 + 0.07 * wave)[:, None], 0, 1)

    d.sculpt(lambda p: box(p, c, half, r), (lo - 0.03, hi + 0.03), 0.013, count, mats[mat], tint, strength=0.3)


d = Ding("Truhe")
for row in range(4):
    y0, y1 = 0.035 + row * 0.140, 0.035 + row * 0.140 + 0.136
    tone = lambda: HONEY * rng.uniform(0.90, 1.06)
    board(d, (-W + 0.03, y0, D - 0.055), (W - 0.03, y1, D - 0.012), tone(), count=420)
    board(d, (-W + 0.03, y0, -D + 0.012), (W - 0.03, y1, -D + 0.055), tone(), count=300)
    for s in (-1, 1):
        a, b = sorted((s * (W - 0.055), s * (W - 0.012)))
        board(d, (a, y0, -D + 0.03), (b, y1, D - 0.03), tone())
board(d, (-W + 0.04, 0.03, -D + 0.04), (W - 0.04, 0.06, D - 0.04), OAK * 0.7)
for sx in (-1, 1):
    for sz in (-1, 1):
        x, z = sx * (W - 0.045), sz * (D - 0.045)
        board(d, (x - 0.052, 0.0, z - 0.052), (x + 0.052, H, z + 0.052), PINK, "anstrich", 0.022, 420)
        d.put(egg_mesh((x, 0.03, z + sz * 0.02), (0.066, 0.036, 0.066), 14, 8), mats["lack"], GOLD)
for y in (0.055, H - 0.045):
    board(d, (-W, y - 0.036, D - 0.045), (W, y + 0.036, D + 0.006), PINK, "anstrich", 0.016, 420)
    for x in np.linspace(-0.56, 0.56, 7):
        d.put(egg_mesh((x, y, D + 0.008), (0.015, 0.015, 0.009), 10, 6), mats["lack"], GOLD)
for i, name in enumerate("LEONIE"):
    shape = plate(letter(name, 0.075), 0.115, 0.022, 700, 0.008)
    tilt = turned(0, 0, 0.05 * np.sin(i * 2.3))
    d.put(moved(shape, (-0.40 + 0.16 * i, 0.285 + 0.010 * np.sin(i * 1.9), D - 0.016), tilt), mats["lack"], WHITE if i % 2 == 0 else GOLD)
for s in (-1, 1):
    # Rope handles at the sides
    way = spline([(s * (W - 0.01), 0.40, -0.12), (s * (W + 0.045), 0.36, -0.08), (s * (W + 0.06), 0.33, 0), (s * (W + 0.045), 0.36, 0.08), (s * (W - 0.01), 0.40, 0.12)], 22)
    d.put(tube(way, 0.018 + 0.003 * np.sin(np.arange(22) * 2.4), 8), mats["filz"], srgb("f3dcb0"))
d.done()

d = Ding("Truhendeckel", HINGE)
R = D - 0.015


def rib(x0, x1, r0, r1, tone, mat, n=22):
    """A strip over the round lid"""
    a = np.linspace(0, np.pi, n)
    rows = []
    for x, r in [(x0, r0), (x0, r1 - 0.006), (x0 + 0.008, r1), (x1 - 0.008, r1), (x1, r1 - 0.006), (x1, r0)]:
        rows.append(np.stack([np.full(n, x), HINGE[1] + 0.004 + 0.88 * r * np.sin(a), r * np.cos(a)], 1))
    v, t, normal = sheet(np.array(rows, F32))
    if ((v - vec(0, HINGE[1], 0)) * normal).sum() < 0:
        t, normal = t[:, ::-1], -normal
    d.put((v, t, normal), mats[mat], tone)


staves = 9
for i in range(staves):
    a0, a1 = np.pi * i / staves + 0.012, np.pi * (i + 1) / staves - 0.012
    a = np.linspace(a0, a1, 5)
    ring_ = []
    for x, r in [(-W + 0.02, R - 0.045), (-W + 0.02, R - 0.006), (-W + 0.028, R), (W - 0.028, R), (W - 0.02, R - 0.006), (W - 0.02, R - 0.045)]:
        ring_.append(np.stack([np.full(5, x), HINGE[1] + 0.004 + 0.88 * r * np.sin(a), r * np.cos(a)], 1))
    v, t, normal = sheet(np.array(ring_, F32))
    if ((v - vec(0, HINGE[1], 0)) * normal).sum() < 0:
        t, normal = t[:, ::-1], -normal
    d.put((v, t, normal), mats["holz"], np.clip(HONEY * rng.uniform(0.90, 1.06), 0, 1))
# The inside, seen when the lid stands open, and both round ends
a = np.linspace(0, np.pi, 26)
inner = np.array([np.stack([np.full(26, x), HINGE[1] + 0.004 + 0.88 * (R - 0.03) * np.sin(a), (R - 0.03) * np.cos(a)], 1) for x in (-W + 0.02, W - 0.02)], F32)
v, t, normal = sheet(inner)
if ((v - vec(0, HINGE[1], 0)) * normal).sum() > 0:
    t, normal = t[:, ::-1], -normal
d.put((v, t, normal), mats["filz"], srgb("bfe6f5"))
# Gold stars on the lining
for i, (x, b) in enumerate([(-0.42, 1.1), (-0.16, 1.9), (0.10, 1.05), (0.36, 1.75), (-0.38, 2.4), (0.30, 2.45)]):
    r = R - 0.034
    inward = vec(0, -np.sin(b), -np.cos(b))
    side = vec(1, 0, 0)
    frame = np.stack([side, np.cross(inward, side), inward])
    at = vec(x, HINGE[1] + 0.004 + 0.88 * r * np.sin(b), r * np.cos(b))
    d.put(moved(plate(star(0.052 + 0.014 * (i % 2)), 0.09, 0.010, 200, 0.004), at, frame), mats["lack"], GOLD)
for s in (-1, 1):
    for x, out in ((s * (W - 0.018), s), (s * (W - 0.045), -s)):
        rows = np.array([[(x, HINGE[1] + 0.004 + 0.88 * q * np.sin(b), q * np.cos(b)) for b in a] for q in (0.002, R * 0.6, R - 0.004)], F32)
        v, t, normal = sheet(rows)
        if (normal[:, 0] * out).sum() < 0:
            t, normal = t[:, ::-1], -normal
        d.put((v, t, normal), mats["holz"], OAK * 0.95)
for x in (-W + 0.012, W - 0.092):
    rib(x, x + 0.08, R - 0.05, R + 0.012, PINK, "anstrich")
rib(-0.04, 0.04, R - 0.02, R + 0.010, PINK, "anstrich")
for x in (-W + 0.052, 0, W - 0.052):
    for b in np.linspace(0.25, np.pi - 0.25, 7):
        r = R + 0.012
        d.put(egg_mesh((x, HINGE[1] + 0.88 * r * np.sin(b), r * np.cos(b)), (0.014, 0.014, 0.014), 10, 6), mats["lack"], GOLD)
board(d, (-W + 0.005, H + 0.002, D - 0.05), (W - 0.005, H + 0.052, D + 0.004), PINK, "anstrich", 0.016, 420)
lock = plate(heart(0.23), 0.14, 0.036, 900, 0.014)
d.put(moved(lock, (0, H - 0.022, D + 0.004)), mats["lack"], GOLD)
hole = plate(lambda p: np.minimum(np.hypot(p[:, 0], p[:, 1] - 0.016) - 0.016, np.maximum(np.abs(p[:, 0]) - 0.008, np.abs(p[:, 1] + 0.012) - 0.026)), 0.05, 0.010, 200, 0.003, 0.004)
d.put(moved(hole, (0, H - 0.022, D + 0.036)), mats["lack"], BARK * 0.6)
d.done()

# A colourful heap that looks out of the box
d = Ding("Truheninhalt")
tones = [PINK, GOLD, MINT, SKY, LILAC, CORAL, ROSE, HONEY, LEAF]
for i in range(26):
    x, z = rng.uniform(-0.49, 0.49), rng.uniform(-0.25, 0.25)
    y = 0.13 + 0.42 * (i / 26) - 0.10 * (abs(x) / 0.5) ** 2 * (i / 26)
    half = [vec(0.085, 0.085, 0.085), vec(0.15, 0.045, 0.07), vec(0.06, 0.13, 0.06)][i % 3]
    turn = turned(rng.uniform(-0.6, 0.6), rng.uniform(0, 3), rng.uniform(-0.6, 0.6))
    shape = solid(lambda p: box(p, (0, 0, 0), half, 0.018), -half - 0.03, half + 0.03, 0.013, 220)
    reach = np.abs(moved(shape, (0, 0, 0), turn)[0]).max(0)
    x, z = np.clip(x, -0.565 + reach[0], 0.565 - reach[0]), np.clip(z, -0.32 + reach[2], 0.32 - reach[2])
    d.put(moved(shape, (x, y, z), turn), mats["holz" if i % 3 == 1 else "anstrich"], tones[i % 9])
d.done()

# --- the board for the cards --------------------------------------------------------

d = Ding("Kartentafel")
half = vec(0.90, 0.62, 0.020)
d.sculpt(lambda p: box(p, (0, 0, -0.022), half, 0.012), (-half - 0.05, half + 0.05), 0.022, 500, mats["filz"], srgb("f3cf9e"), strength=0.1)
for s in (-1, 1):
    for lo, hi in [((-0.93, s * 0.62 - 0.035, -0.04), (0.93, s * 0.62 + 0.035, 0.022)), ((s * 0.90 - 0.035, -0.62, -0.04), (s * 0.90 + 0.035, 0.62, 0.020))]:
        board(d, lo, hi, np.minimum(ROSE * 1.02, 1), "anstrich", 0.016, 420)
    for t_ in (-1, 1):
        d.put(moved(plate(heart(0.15), 0.10, 0.026, 420, 0.010), (s * 0.90, t_ * 0.62, 0.016)), mats["lack"], PINK)
for card in range(6):
    x, y = (card % 3 - 1) * 0.54, 0.27 - 0.54 * (card // 3)
    d.put(egg_mesh((x, y + 0.222, 0.066), (0.017, 0.017, 0.017), 12, 8), mats["lack"], [PINK, GOLD, MINT, SKY, LILAC, CORAL][card])
d.done()

out = ROOT / "assets/bausteine"
export(out / "Bausteine.glb", HERE / "Bausteine.blend", uv=False)

# --- the pictures --------------------------------------------------------------------

text = (ROOT / "src/bricks/cards.rs").read_text()
CARDS = [(name, [(k, int(x), int(h)) for k, x, h in re.findall(r"\((\w+), (\d+), (\d+)\)", body)]) for name, body in re.findall(r'Card \{ name: "(.+?)".*?parts: &\[(.*?)\] \}', text)]
assert len(CARDS) == 6 and all(p for _, p in CARDS)
WIDE = {"Beam": 3, "Arch": 4, "Roof": 2}
TALL = {"Beam": 0.5, "Pillar": 2, "Arch": 2, "Flag": 2.25}
PAPERS = [srgb(c) for c in ("ffe1ea", "fff0c9", "dbeffc", "e7e0fb", "ffe6d2", "ddf3e4")]

scene = bpy.context.scene
for obj in list(scene.objects):
    obj.hide_render = True
scene.world = bpy.data.worlds.new("Papier")
scene.world.use_nodes = True
scene.world.node_tree.nodes["Background"].inputs[0].default_value = (1.0, 0.97, 0.93, 1)
scene.world.node_tree.nodes["Background"].inputs[1].default_value = 0.85
bpy.ops.object.light_add(type="AREA", location=(-2.6, -4.2, 5.4))
lamp = bpy.context.object
lamp.data.energy, lamp.data.size, lamp.data.color = 270, 2.2, (1, 0.94, 0.86)
lamp.rotation_euler = (0.62, 0, -0.55)
bpy.ops.object.camera_add()
camera = bpy.context.object
camera.data.type = "ORTHO"
scene.camera = camera
scene.render.engine = "CYCLES"
scene.cycles.samples = 48
scene.cycles.use_denoising = True
scene.render.film_transparent = True
scene.render.resolution_x = scene.render.resolution_y = 512
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.view_settings.view_transform = "Standard"
SIZE = 512
gy, gx = np.mgrid[:SIZE, :SIZE] / (SIZE - 1) * 2 - 1
for index, (name, plan) in enumerate(CARDS):
    used, shown = set(), []
    wide = max(x + WIDE.get(k, 1) for k, x, _ in plan) * U
    tall = max(h * 0.5 + TALL.get(k, 1) for k, _, h in plan) * U
    for kind, x, h in plan:
        # Always the next unused part of this kind, so the colours vary
        i = next(i for i, k in enumerate(SET) if k == kind and i not in used)
        used.add(i)
        o = bpy.data.objects.new(f"Karte.{name}.{i}", parts[i].data)
        scene.collection.objects.link(o)
        o.location = ((x + WIDE.get(kind, 1) / 2) * U - wide / 2, 0, h * U / 2)
        shown.append(o)
    # From the front, a little from above and from the left
    yaw, tilt = -0.36, 0.20
    way = np.array([np.sin(yaw) * np.cos(tilt), -np.cos(yaw) * np.cos(tilt), np.sin(tilt)])
    camera.location = tuple(np.array([0, 0, tall / 2]) + way * 9)
    camera.rotation_euler = (np.pi / 2 - tilt, 0, yaw)
    camera.data.ortho_scale = max(wide * 1.18, tall * 1.18, 1.35) + 0.30
    file = out / f"Karte{index + 1}.png"
    scene.render.filepath = str(file)
    bpy.ops.render.render(write_still=True)
    for o in shown:
        bpy.data.objects.remove(o)
    picture = bpy.data.images.load(str(file))
    px = np.array(picture.pixels[:], F32).reshape(SIZE, SIZE, 4)
    alpha = px[..., 3:4]
    # A round field of colour on paper, rows start at the foot of the picture
    paper = np.zeros((SIZE, SIZE, 3), F32)
    tone = np.asarray(PAPERS[index], F32) ** (1 / 2.2)
    paper[:] = np.clip(tone * 0.35 + 0.65, 0, 1)
    disc = step(0.80, 0.78, np.hypot(gx, gy * 1.0)).astype(F32)[..., None]
    paper = paper * (1 - disc) + tone * disc
    lowest = np.argwhere(alpha[..., 0] > 0.5)[:, 0].min() / (SIZE - 1) * 2 - 1
    reach = 0.5 * np.ptp(np.argwhere(alpha[..., 0] > 0.5)[:, 1]) / (SIZE - 1) * 2 + 0.10
    shadow = np.clip(1 - np.hypot(gx / reach, (gy - lowest - 0.03) / 0.075), 0, 1).astype(F32)[..., None]
    paper = paper * (1 - 0.34 * shadow ** 0.7 * vec(0.6, 0.9, 0.8))
    px[..., :3] = paper * (1 - alpha) + px[..., :3] * alpha
    px[..., 3] = 1
    picture.pixels[:] = px.reshape(-1)
    picture.filepath_raw = str(file)
    picture.file_format = "PNG"
    picture.save()
    print(file.name, name, file.stat().st_size)
