"""Tileable surfaces of the scenery, stacked into assets/welt/Muster.png.
Run with Blender -b --factory-startup --python art/welt/muster.py

Every layer holds the slope of the relief in red and green, the height in blue
and a slow change of tone in alpha. The game projects them without coordinates,
so furniture, plants, rocks and props share the same nine materials.
The order of the layers is repeated in src/world.rs.
"""

import struct
import sys
import zlib
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "figuren"))
from stoff import F32, fibres, field, soften, step

SIZE = 512
OUT = HERE.parents[1] / "assets/welt/Muster.png"
Y, X = np.mgrid[0:SIZE, 0:SIZE].astype(F32) / SIZE


def level(a, low=0.02, high=0.98):
    a0, a1 = np.quantile(a, [low, high])
    return np.clip((a - a0) / (a1 - a0), 0, 1)


def streaks(seed, across, along):
    """Periodic noise that is stretched along the rows."""
    rng = np.random.default_rng(seed)
    fx, fy = np.fft.rfftfreq(SIZE)[None], np.fft.fftfreq(SIZE)[:, None]
    keep = np.exp(-((fx * across * 2.7) ** 2) - (fy * along * 2.7) ** 2)
    out = np.fft.irfft2(np.fft.rfft2(rng.normal(size=(SIZE, SIZE))) * keep, (SIZE, SIZE))
    return ((out - out.mean()) / out.std()).astype(F32)


def cells(seed, count):
    """Distances to the two nearest of some points, and a tone per cell."""
    rng = np.random.default_rng(seed)
    p = rng.random((count, 2))
    d = np.full((3, SIZE, SIZE), 9.0, F32)
    own = np.zeros((SIZE, SIZE), F32)
    for (px, py), tone in zip(p, rng.random(count)):
        dx = np.abs(X - px)
        dy = np.abs(Y - py)
        r = np.hypot(np.minimum(dx, 1 - dx), np.minimum(dy, 1 - dy))
        first = r < d[0]
        own[first] = tone
        d[2] = r
        d = np.sort(d, axis=0)
    return d[0], d[1], own


def plush():
    pile = fibres(SIZE, 9000, 15, 2.6, 0.9, 11) * 0.62 + field(SIZE, 5, 7) * 0.62
    return pile + 0.36 * fibres(SIZE, 9000, 8, 1.8, 0.55, 12), 2.2


def felt():
    return fibres(SIZE, 15000, 13, 0.9, 0.5, 21) + 0.33 * field(SIZE, 22, 4), 1.4


def knit():
    """Rows of V-shaped stitches from thick, slightly fuzzy yarn."""
    columns, rows = 12, 15
    out = np.zeros((SIZE, SIZE), F32)
    wobble = 0.05 * streaks(3, 30, 30)
    u = X * columns + wobble
    for shift in (-1, 0, 1):
        for side in (-1, 1):
            v = Y * rows + shift * 0.5
            cx = u - np.floor(u) - 0.5 - side * 0.235
            cy = (v - np.floor(v) - 0.5) / 1.0 - side * cx * -1.15
            leaf = 1 - (cx / 0.235) ** 2 - (cy / 0.62) ** 2
            out = np.maximum(out, np.sqrt(np.clip(leaf, 0, 1)) * (1 - 0.12 * abs(shift)))
    thread = 0.5 + 0.5 * np.sin((X * columns * 6 + Y * rows * 2) * 2 * np.pi)
    return out + 0.10 * thread * out + 0.22 * fibres(SIZE, 9000, 9, 1.6, 0.5, 13), 3.2


def linen():
    n = 44
    warp = np.sin(np.pi * (X * n + 0.18 * streaks(5, 4, 40))) ** 2
    weft = np.sin(np.pi * (Y * n + 0.18 * streaks(6, 40, 4))) ** 2
    over = (np.floor(X * n) + np.floor(Y * n)) % 2
    h = np.where(over == 0, 0.62 * warp + 0.38 * weft, 0.38 * warp + 0.62 * weft)
    return h + 0.30 * fibres(SIZE, 7000, 10, 0.8, 0.5, 14), 1.9


def wood():
    """Growth rings that bend around two knots, with fine open pores."""
    bend = 0.55 * streaks(31, 60, 150)
    for kx, ky in [(0.28, 0.31), (0.77, 0.74)]:
        dx = (X - kx + 0.5) % 1 - 0.5
        dy = (Y - ky + 0.5) % 1 - 0.5
        bend += 1.5 * np.exp(-((dx / 0.055) ** 2) - (dy / 0.15) ** 2)
    ring = 0.5 + 0.5 * np.sin(2 * np.pi * (9 * X + bend))
    pores = np.clip(streaks(32, 1.1, 26), 0, 3)
    return 0.62 * ring**0.6 + 0.34 * streaks(33, 2.4, 80) * 0.4 - 0.26 * pores, 1.15


def paper():
    """Matt paint and thick paper: soft pulp with loose, short fibres."""
    pulp = field(SIZE, 43, 2.4) * 0.55 + field(SIZE, 44, 9) * 0.45
    return pulp + 0.55 * fibres(SIZE, 7000, 20, 0.9, 0.7, 15), 1.0


def bark():
    a = streaks(51, 13, 74) + 0.55 * streaks(52, 6, 30)
    plates = 1 - np.abs(np.tanh(a * 1.25))
    ridge = 1 - level(plates) ** 1.7
    return ridge + 0.20 * streaks(53, 2, 9) + 0.12 * field(SIZE, 54, 2), 3.4


def meadow():
    tufts = fibres(SIZE, 5200, 15, 0.9, 1.3, 61)
    return 0.75 * tufts + 0.75 * field(SIZE, 62, 9) + 0.30 * fibres(SIZE, 9000, 8, 1.0, 0.7, 63), 2.4


def rock():
    near, second, own = cells(71, 34)
    crack = step(0.0, 0.028, second - near + 0.006 * streaks(72, 7, 7))
    facet = 0.45 * own + 0.5 * field(SIZE, 73, 17) + 0.28 * field(SIZE, 74, 4)
    return crack * (0.62 + 0.5 * facet) + 0.10 * field(SIZE, 75, 1.6), 2.6


LAYERS = [plush, felt, knit, linen, wood, paper, bark, meadow, rock]


def layer(index, make):
    height, strength = make()
    height = level(height.astype(F32))
    smooth = soften(height, 0.55)
    dx = (np.roll(smooth, -1, 1) - np.roll(smooth, 1, 1)) * strength
    dy = (np.roll(smooth, -1, 0) - np.roll(smooth, 1, 0)) * strength
    scale = 1 / np.sqrt(1 + dx * dx + dy * dy)
    slow = 0.72 * field(SIZE, 90 + index, 48) + 0.28 * field(SIZE, 110 + index, 14)
    return np.stack([0.5 - 0.5 * dx * scale, 0.5 - 0.5 * dy * scale, height, level(slow)], -1)


def png(path, pixels):
    h, w, _ = pixels.shape
    rows = np.zeros((h, w * 4 + 1), np.uint8)
    rows[:, 1:] = np.round(np.clip(pixels, 0, 1) * 255).astype(np.uint8).reshape(h, -1)
    # Differences between neighbours compress far better than the raw values.
    rows[:, 0] = 1
    rows[:, 5:] = rows[:, 5:] - rows[:, 1:-4]

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    head = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(rows.tobytes(), 9)) + chunk(b"IEND", b"")
    )


if __name__ == "__main__":
    OUT.parent.mkdir(exist_ok=True)
    stack = np.concatenate([layer(i, make) for i, make in enumerate(LAYERS)])
    png(OUT, stack)
    print("Muster", stack.shape, OUT.stat().st_size)
