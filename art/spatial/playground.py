"""Blender authoring dimensions, in metres relative to the garden."""

import itertools
from math import cos, sin

ARCH = [10.4, 0, -0.9]
ARCH_TURN = -0.69
SWING = [14.1, 2.75, 2.2]
ROPE, SEAT = 2.25, 0.85
TOWER = [17.2, 0, -3]
DECK, DECK_HALF = 1.9, [1.2, 1]
CHUTE = [1.9, 1.80, 1.47, 1.28, 1, 0.62, 0.42, 0.28, 0.24]
CHUTE_STEP = 0.5
LADDER_X, NET_X, NET_FOOT = -0.6, 0.6, 2.0
RAIL, RAIL_Z, RAIL_LONG = 2.75, -0.45, 2.6
POLE = [1.72, 0.55]
SAND = [18.9, 0, 4]
SAND_HALF, SAND_TOP, RIM = [2.1, 1.55], 0.1, 0.2
BOWL_AT = [SAND[0] + 1.35, 0.2, SAND[2] - SAND_HALF[1] - 0.28]
INA_AT = [SAND[0] - 1.45, SAND_TOP, SAND[2] - 0.85]
SWING_FOCUS = [SWING[0], 1.35, SWING[2] + SEAT * 0.2]
SAND_VIEW = [0, 3.7, 4.9]
PARAMS = {k: v for k, v in globals().copy().items() if k.isupper()}


def collision():
    """Static physics proxies. Hull vertices are relative to the tower."""
    result = []

    def add(key, center, size, lean=0, kind="box"):
        result.append({"id": key, "shape": kind, "center": center, "size": size, "lean": lean})

    add("meadow", [16.5, -0.16, 0.7], [13.4, 0.32, 13.4])
    x, _, z = TOWER
    w, d = DECK_HALF
    add("tower", [x, DECK / 2 - 0.03, z], [2.2, DECK - 0.06, 1.9])
    for i, (a, b) in enumerate([(-w, -d), (w, -d), (-w, d), (w, d)]):
        add(f"post.{i}", [x + a, DECK + 1, z + b], [0.16, 2, 0.16])
    rails = [
        (-w, -d, w, -d),
        (-w, -d, -w, -0.62),
        (-w, 0.62, -w, d),
        (-w, d, -0.98, d),
        (-0.22, d, 0.08, d),
        (1.12, d, w, d),
        (w, 0.05, w, 0.12),
    ]
    for i, (a, b, c, e) in enumerate(rails):
        add(
            f"rail.{i}",
            [x + (a + c) / 2, DECK + 0.275, z + (b + e) / 2],
            [abs(c - a) + 0.08, 0.55, abs(e - b) + 0.08],
        )
    for side in (-1, 1):
        for tilt in (-1, 1):
            add(
                f"swing.{side}.{tilt}",
                [SWING[0] + tilt * 0.46, 1.35, SWING[2] + side * 1.8],
                [0.12, 2.85, 0.12],
                tilt * 0.32,
            )
    for side in (-1, 1):
        add(
            f"end.{side}",
            [x + w + 0.28 + RAIL_LONG + 0.42, 1.35, z + RAIL_Z + side * 0.27],
            [0.12, 2.7, 0.12],
        )
    for side in (-1, 1):
        add(
            f"arch.{side}",
            [ARCH[0] + cos(ARCH_TURN) * side * 1.05, 1.2, ARCH[2] - sin(ARCH_TURN) * side * 1.05],
            [0.15, 2.4],
            kind="cylinder",
        )
    add("pole", [x + POLE[0], (DECK + 1.6) / 2, z + POLE[1]], [0.03, DECK + 1.6], kind="cylinder")
    add("parasol", [SAND[0] + 2.37, 1, SAND[2] - 1.8], [0.05, 2], kind="cylinder")
    add("bench", [BOWL_AT[0], 0.16, BOWL_AT[2]], [1.4, 0.32, 0.26])
    add(
        "net",
        TOWER,
        [
            [a, y, b]
            for a in (NET_X - 0.42, NET_X + 0.42)
            for y, b in [(0, d), (DECK - 0.2, d), (0, NET_FOOT - 0.42)]
        ],
        kind="hull",
    )
    for i, (a, b) in enumerate(itertools.pairwise(CHUTE)):
        if min(a, b) - 0.16 < 0.2:
            break
        add(
            f"slide.{i}",
            TOWER,
            [
                [-w - n * CHUTE_STEP, y, side]
                for side in (-0.34, 0.34)
                for n, h in [(i, a), (i + 1, b)]
                for y in (0, h - 0.16)
            ],
            kind="hull",
        )
    return result


def definition():
    return {
        "space": "garden",
        "dimensions": PARAMS,
        "proxies": collision(),
        "spawn": ARCH,
        "navigation": {"ina": INA_AT, "slide": CHUTE, "deck": TOWER},
        "interactions": {"seat": SWING, "tower": TOWER, "sand": SAND, "treasure": BOWL_AT},
        "camera": {"swing": SWING_FOCUS, "sand_offset": SAND_VIEW},
        "bindings": {
            "arch": "Rosenbogen",
            "tower": "Spielturm",
            "frame": "Schaukelgestell",
            "slide": "Wellenrutsche",
            "sand": "Sandkasten",
            "treasure": "Schatzschale",
            "ground": "Spielwiese",
        },
    }
