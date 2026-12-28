"""The letters of the title "Leonie & Ina", plump like satin cushions on a dark felt base.
Rebuild with Blender -b --factory-startup --python art/titel/build.py

Every letter is drawn here with round strokes, no font is involved. A small
letter is 1 high, the origin of each node lies in the middle of its foot.
src/title.rs sets them in front of the camera. LETTERS there repeats the half
widths printed at the end.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "welt"))
from werkzeug import F32, Ding, blend, egg_mesh, export, fresh, join, paint, sheet, spline, srgb, step, vec

fresh()
mats = {name: paint(name, roughness=rough) for name, rough in [("lack", 0.24), ("filz", 0.95), ("zauber", 0.3)]}
R = 0.205  # half the width of a stroke


def arc(cx, cy, rx, ry, start, end, n=40):
    a = np.radians(np.linspace(start, end, n))
    return np.stack([cx + rx * np.cos(a), cy + ry * np.sin(a)], 1)


def curve(*points):
    p = np.array([(x, y, 0) for x, y in points], F32)
    return spline(p, 48)[:, :2]


def line(*points):
    p = np.array(points, F32)
    return np.concatenate([np.linspace(a, b, 12, endpoint=False) for a, b in zip(p[:-1], p[1:])] + [p[-1:]])


# Strokes, and the place of a heart instead of the dot
LETTERS = [
    ("L", [curve((0.06, 1.62), (0.01, 1.1), (0.0, 0.5), (0.05, 0.08), (0.40, 0.0), (0.98, 0.10))], None),
    ("e", [line((0.07, 0.53), (0.50, 0.55), (0.93, 0.57)), arc(0.50, 0.50, 0.44, 0.50, 8, 322)], None),
    ("o", [arc(0.50, 0.50, 0.47, 0.50, 0, 360, 60)], None),
    ("n", [line((0.02, 0.98), (0.0, 0.0)), curve((0.02, 0.62), (0.18, 0.90), (0.46, 1.0), (0.74, 0.86), (0.82, 0.52), (0.84, 0.0))], None),
    ("i", [line((0.0, 0.96), (0.0, 0.0))], (0.0, 1.62)),
    ("e", [line((0.07, 0.53), (0.50, 0.55), (0.93, 0.57)), arc(0.50, 0.50, 0.44, 0.50, 8, 322)], None),
    ("&", [curve((1.10, 0.02), (0.62, 0.50), (0.28, 0.98), (0.30, 1.38), (0.56, 1.52), (0.80, 1.32), (0.72, 1.02), (0.36, 0.76), (0.06, 0.46), (0.12, 0.10), (0.46, -0.02), (0.82, 0.16), (1.06, 0.62))], None),
    ("I", [line((0.36, 1.58), (0.36, 0.02)), line((0.04, 1.58), (0.68, 1.58)), line((0.04, 0.02), (0.68, 0.02))], None),
    ("n", [line((0.02, 0.98), (0.0, 0.0)), curve((0.02, 0.62), (0.18, 0.90), (0.46, 1.0), (0.74, 0.86), (0.82, 0.52), (0.84, 0.0))], None),
    ("a", [arc(0.44, 0.49, 0.43, 0.49, 0, 360, 60), curve((0.88, 0.96), (0.88, 0.5), (0.90, 0.12), (1.06, 0.0))], None),
]
CREAM = srgb("fffaf0")
FLAVOURS = {  # top, middle, foot
    "Leonie": ("fffdf4", "ffd9e6", "ff6fa8"),
    "&": ("f3fffb", "bdf0ff", "8f8bff"),
    "Ina": ("fffdf2", "ffe9a3", "ffa437"),
}
BASE, EDGE = srgb("4a1a63"), srgb("8a2f86")


def flat_distance(p, stroke):
    """Distance in the plane to a line of points"""
    a, b = stroke[:-1], stroke[1:]
    q = p[:, None, :2] - a[None]
    ab = (b - a)[None]
    t = np.clip((q * ab).sum(-1) / np.maximum((ab**2).sum(-1), 1e-9), 0, 1)
    return np.sqrt(((q - ab * t[..., None]) ** 2).sum(-1).min(1))


for index, (letter, strokes, dot) in enumerate(LETTERS):
    strokes = [np.asarray(s, F32) for s in strokes]
    every = np.concatenate(strokes)
    middle = float((every[:, 0].min() + every[:, 0].max()) / 2)
    strokes = [s - np.array([middle, 0], F32) for s in strokes]
    half = float(np.abs(np.concatenate(strokes)[:, 0]).max())
    top = 2.0 if dot else float(every[:, 1].max())
    name = "Leonie" if index < 6 else "&" if index == 6 else "Ina"
    tones = [srgb(c) for c in FLAVOURS[name]]
    d = Ding(f"Buchstabe{index}")

    def plane(p):
        out = flat_distance(p, strokes[0])
        for s in strokes[1:]:
            out = join(out, flat_distance(p, s), 0.10)
        return out

    # A cushion: round at the edge, a little flatter on the belly
    def pillow(p):
        r = plane(p)
        z = np.abs(p[:, 2]) / 0.86
        return ((np.maximum(r, 0) ** 2.3 + z**2.3) ** (1 / 2.3) - R) * 0.86

    def colour(v, n):
        y = v[:, 1] / 1.6
        c = blend(np.repeat(tones[2][None], len(v), 0), tones[1], step(-0.10, 0.42, y))
        c = blend(c, tones[0], step(0.35, 0.98, y))
        # Painted light: a soft gleam along the upper left shoulder of each stroke
        gleam = np.clip(n @ np.array([-0.42, 0.62, 0.66], F32), 0, 1)
        return blend(c, CREAM, 0.80 * step(0.90, 0.985, gleam))

    pad = R + 0.06
    d.sculpt(pillow, (vec(-half - pad, -pad, -0.24), vec(half + pad, min(top, 1.7) + pad, 0.24)), 0.024, 5200, mats["lack"], colour, reach=0.10, strength=0.45)

    def base(p):
        r = plane(p) - R - 0.105
        if dot:
            q = p - vec(dot[0] - middle, dot[1], 0)
            r = join(r, np.hypot(q[:, 0], q[:, 1] * 1.05) - 0.375, 0.10)
        z = np.abs(p[:, 2] + 0.13) - 0.075
        return np.hypot(np.maximum(r + 0.05, 0), np.maximum(z + 0.05, 0)) - 0.05 + np.minimum(np.maximum(r + 0.05, z + 0.05), 0)

    def felt(v, n):
        return blend(np.repeat(BASE[None], len(v), 0), EDGE, 0.55 * step(0.0, 1.7, v[:, 1]))

    pad += 0.13
    d.sculpt(base, (vec(-half - pad, -pad, -0.30), vec(half + pad, top + pad, 0.02)), 0.026, 2400, mats["filz"], felt, around_=lambda p: np.minimum(base(p), pillow(p)), reach=0.12, strength=0.55)
    d.done()
    print(f"{letter} halbe Breite {half + R:.3f}")

# The dot of the i, 0.62 wide around its own middle. It beats in the game.
a = np.linspace(0, 2 * np.pi, 72, endpoint=False)
rim = np.stack([16 * np.sin(a) ** 3, 13 * np.cos(a) - 5 * np.cos(2 * a) - 2 * np.cos(3 * a) - np.cos(4 * a) + 2.2], 1) / 32 * 0.62
u = np.linspace(0.0, 1.0, 14)
puff = np.concatenate([np.cos(u * np.pi / 2), -np.cos(u[::-1][1:] * np.pi / 2)])
wide = np.concatenate([np.sin(u * np.pi / 2), np.sin(u[::-1][1:] * np.pi / 2)])
grid = np.stack([np.concatenate([rim * max(w, 0.002), np.full((len(a), 1), 0.17 * z)], 1) for w, z in zip(wide, puff)]).astype(F32)
v, t, n = sheet(grid, wrap=True)
if (n * v).sum() < 0:
    t, n = t[:, ::-1], -n
heart = Ding("Titelherz")
heart.put((v, t, n), mats["zauber"], blend(np.repeat(srgb("e0144f")[None], len(v), 0), srgb("ff86a8"), step(-0.12, 0.26, v[:, 1])))
heart.put(egg_mesh((-0.13, 0.13, 0.135), (0.058, 0.040, 0.022), 12, 7), mats["lack"], CREAM)
heart.done()

ROOT = HERE.parents[1]
export(ROOT / "assets/titel/Titel.glb", uv=False)
