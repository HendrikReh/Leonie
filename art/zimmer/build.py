"""Rebuild the bedroom with Blender -b --factory-startup --python art/zimmer/build.py.
Authoring coordinates follow the Bevy room (y up, +z towards the player).
Each furniture group becomes a multi-material mesh with a stable game_id.
"""

import math
import random
from math import cos, pi, sin, tau
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/zimmer"
OUT.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
rng = random.Random(78)
V = Vector
milk = 0xFFF8EE
white = 0xFFFDFB
berry = 0xC83368
pink = 0xF66E9E
blush = 0xFFB5C8
shell = 0xFFDAE0
rose = 0xE34E79
sky = 0x94D8ED
blue = 0x4383BE
navy = 0x2D3E6F
sea = 0x63C7B9
gold = 0xFFC553
mint = 0xB9E8D2
red = 0xE43948
plum = 0x713765
ink = 0x382641
oak = 0xCF8957
honey = 0xEAB277
cream = 0xFFE6BF
violet = 0x9B85CD
leaf = 0x489975
rainbow = [rose, 0xFF9560, gold, sea, blue, violet]


def xyz(p):
    x, y, z = p
    return (x, -z, y)


def linear(c):
    return tuple(
        ((v + 0.055) / 1.055) ** 2.4 if v > 0.04045 else v / 12.92
        for v in [(c >> n & 255) / 255 for n in (16, 8, 0)]
    ) + (1.0,)


materials = {}


def paint(key):
    if key in materials:
        return materials[key]
    c, kind = key if isinstance(key, tuple) else (key, "matte")
    m = bpy.data.materials.new(f"{kind} {c:06x}")
    m.use_nodes = True
    shader = m.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = m.diffuse_color = linear(c)
    shader.inputs["Roughness"].default_value = {
        "lacquer": 0.34,
        "cloth": 0.94,
        "crystal": 0.24,
        "wood": 0.62,
    }.get(kind, 0.78)
    if kind in ("crystal", "glow", "sky"):
        shader.inputs["Emission Color"].default_value = linear(c)
        shader.inputs["Emission Strength"].default_value = {
            "crystal": 1.35,
            "glow": 2.8,
            "sky": 0.46,
        }[kind]
    materials[key] = m
    return m


groups = {}


def group(name, at=(0, 0, 0), parent=None):
    global current
    current = name
    groups[name] = [V(at), parent, [], [], [], []]


def mesh(verts, faces, c, soft=False):
    at, _, points, polys, colors, smooth = groups[current]
    start = len(points)
    points.extend(xyz(V(p) - at) for p in verts)
    for i, face in enumerate(faces):
        polys.append(tuple(start + index for index in face))
        colors.append(c[i % len(c)] if isinstance(c, list) else c)
        smooth.append(soft)


def rot(a):
    if isinstance(a, Matrix):
        return a
    return Matrix.Rotation(a, 3, "Z")


shapes = {}


def box(p, d, c, r=0.018, a=0):
    # Reuse the bevel topology for repeated planks, rails and picture frames.
    r = min(r, min(d) * 0.48)
    key = (*d, r)
    if key not in shapes:
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0)
        bmesh.ops.scale(bm, vec=V(d), verts=bm.verts[:])
        if r > 0:
            bmesh.ops.bevel(
                bm,
                geom=bm.edges[:],
                offset=r,
                segments=3 if r > 0.03 else 2,
                affect="EDGES",
                profile=0.5,
            )
        bm.verts.index_update()
        shapes[key] = (
            [v.co.copy() for v in bm.verts],
            [[v.index for v in face.verts] for face in bm.faces],
        )
        bm.free()
    verts, faces = shapes[key]
    R = rot(a)
    mesh([V(p) + R @ v for v in verts], faces, c)


def rings(rows, c, soft=True, cap=True):
    n = len(rows[0])
    faces = []
    for j in range(len(rows) - 1):
        for i in range(n):
            k = j * n + i
            l = j * n + (i + 1) % n
            faces.append((k, k + n, l + n, l))
    if cap:
        faces.extend(
            [
                tuple(range(n)),
                tuple(reversed(range((len(rows) - 1) * n, len(rows) * n))),
            ]
        )
    mesh([p for row in rows for p in row], faces, c, soft)


def oval(p, d, c, a=0, n=12, soft=True):
    R = rot(a)
    rows = []
    for j in range(n // 2 + 1):
        v = pi * (j / (n // 2) - 0.5)
        rows.append(
            [
                V(p)
                + R
                @ V(
                    (
                        d[0] * max(0.002, cos(v)) * sin(u) / 2,
                        d[1] * sin(v) / 2,
                        d[2] * max(0.002, cos(v)) * cos(u) / 2,
                    )
                )
                for u in [tau * i / n for i in range(n)]
            ]
        )
    rings(rows, c, soft)


def pipe(path, r, c, n=8):
    pts = list(map(V, path))
    rows = []
    for i, p in enumerate(pts):
        tangent = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        if i == 0:
            normal = tangent.orthogonal().normalized()
        normal = (normal - normal.dot(tangent) * tangent).normalized()
        other = tangent.cross(normal)
        radius = r[i] if isinstance(r, list) else r
        rows.append(
            [
                p + radius * (normal * cos(tau * j / n) + other * sin(tau * j / n))
                for j in range(n)
            ]
        )
    rings(rows, c)


def heart(x, y, z, s, c):
    for sign in (-1, 1):
        oval(
            (x + sign * s * 0.17, y, z),
            (s * 0.59, s * 0.94, s * 0.24),
            c,
            -sign * 0.69,
            16,
        )


def star(x, y, z, r, c):
    pts = [
        (
            x + sin(i * pi / 5) * r * (0.46 if i % 2 else 1),
            y + cos(i * pi / 5) * r * (0.46 if i % 2 else 1),
            z,
        )
        for i in range(10)
    ]
    mesh(
        pts + [(x, y, z + r * 0.16), (x, y, z - 0.015)],
        [(10, (i + 1) % 10, i) for i in range(10)]
        + [(11, i, (i + 1) % 10) for i in range(10)],
        c,
    )


def arch(x, y, z, r, w):
    for i, c in enumerate(rainbow):
        radius = r - i * w
        pipe(
            [
                (x - radius * cos(a), y + radius * sin(a), z)
                for a in [pi * k / 28 for k in range(29)]
            ],
            w * 0.45,
            c,
        )
    for side in (-1, 1):
        for j in (-1, 0, 1):
            oval(
                (
                    x + side * (r - w * 2.5) + j * w * 1.6,
                    y + (1 - abs(j)) * w * 0.5,
                    z + w * 0.6,
                ),
                (w * 3, w * 2.2, w),
                white,
            )


def paper(x, y, z, w, h, motif):
    box((x, y, z), (w, h, 0.017), white, 0.005)
    box((x, y + h / 2, z + 0.014), (w * 0.35, 0.063, 0.012), cream, 0, 0.08)
    z += 0.025
    s = min(w, h)
    if motif == "owl":
        box((x, y, z), (w * 0.91, h * 0.93, 0.01), 0x302D46, 0)
        pipe(
            [
                (x - s * 0.37, y - s * 0.34, z + 0.02),
                (x + s * 0.37, y - s * 0.29, z + 0.02),
            ],
            s * 0.025,
            oak,
        )
        for i in range(35):
            t = tau * i / 35
            oval(
                (x + s * 0.25 * cos(t), y + s * 0.32 * sin(t), z + 0.025),
                (s * 0.105, s * rng.uniform(0.13, 0.21), 0.024),
                milk,
                -t,
                8,
            )
        oval((x, y, z + 0.031), (s * 0.54, s * 0.69, 0.03), white)
        for sign in (-1, 1):
            oval(
                (x + sign * s * 0.135, y + s * 0.12, z + 0.06),
                (s * 0.2, s * 0.2, 0.04),
                ink,
            )
            oval(
                (x + sign * s * 0.135 - 0.017, y + s * 0.15, z + 0.082),
                (s * 0.056, s * 0.056, 0.015),
                white,
            )
        oval((x, y, z + 0.058), (s * 0.1, s * 0.14, 0.05), oak)
    elif motif == "rainbow":
        arch(x, y - s * 0.2, z, s * 0.41, s * 0.052)
    elif motif == "rabbit":
        for side in [-1, 1]:
            oval(
                (x + side * s * 0.12, y + s * 0.28, z),
                (s * 0.16, s * 0.37, 0.03),
                violet,
                -side * 0.29,
            )
            for i in range(5):
                oval(
                    (x + side * s * (0.07 + i * 0.04), y + s * (0.46 - i * 0.013), z),
                    (s * 0.05, s * 0.068, 0.025),
                    plum,
                )
        oval((x, y - s * 0.21, z), (s * 0.53, s * 0.46, 0.031), violet)
        oval((x, y + s * 0.05, z + 0.02), (s * 0.4, s * 0.39, 0.036), plum)
        for side in [-1, 1]:
            oval(
                (x + s * 0.095 * side, y + s * 0.08, z + 0.043),
                (s * 0.054, s * 0.065, 0.02),
                white,
            )
        heart(x, y, z + 0.051, s * 0.10, pink)
    elif motif == "strawberry":
        heart(x, y - s * 0.07, z, s * 0.69, red)
        for i in range(3):
            oval(
                (x, y + s * 0.24, z + 0.065),
                (s * 0.13, s * 0.39, 0.034),
                leaf,
                (i - 1) * 1.03,
            )
            for j in range(3 - i):
                oval(
                    (
                        x + s * (j - (2 - i) / 2) * 0.16,
                        y - s * (i * 0.13 - 0.03),
                        z + 0.087,
                    ),
                    (s * 0.032, s * 0.07, 0.014),
                    white,
                    0.32,
                )
    else:
        for i, c in enumerate([pink, gold, violet, rose, sea]):
            dx = (i - 2) * s * 0.15
            yy = y + s * (0.32 - 0.09 * abs(i - 2))
            pipe([(x, y - s * 0.38, z), (x + dx, yy, z)], s * 0.012, leaf, 5)
            heart(x + dx, yy, z + 0.022, s * 0.22, c)
        heart(x, y - s * 0.22, z + 0.035, s * 0.19, plum)


def shell_room():
    group("Dielen")
    for row in range(22):
        z = -4.31 + row * 0.412
        x = -7.55
        while x < 7.54:
            length = min(7.55 - x, rng.uniform(1.7, 3.8))
            box(
                (x + length / 2, -0.057, z),
                (length - 0.008, 0.11, 0.41),
                (
                    rng.choice([0xE5B587, 0xDEAD7C, 0xEAC098, 0xE3B082, 0xD7A378]),
                    "wood",
                ),
                0.007,
            )
            if length > 0.6:
                for i in range(3):
                    a = z + rng.uniform(-0.17, 0.17)
                    start = x + length * rng.uniform(0.03, 0.61)
                    pipe(
                        [
                            (start + r * length * 0.33, 0.001, a + 0.007 * sin(r * 6))
                            for r in [0, 0.28, 0.66, 1]
                        ],
                        [0.001, 0.005, 0.004, 0.001],
                        0xCF986C,
                        5,
                    )
            x += length
    group("Waende")
    box((0.0, 7.48, -4.57), (15.2, 3.18, 0.15), 0xFFF6E8)
    box((0.0, 5.847, -4.455), (15.16, 0.116, 0.107), milk)
    for side in (-1, 1):
        box((side * 7.58, 7.48, 0), (0.16, 3.18, 9.1), 0xFBEBE2)
        box((side * 7.467, 5.847, 0), (0.107, 0.116, 9.1), milk)
    box((0.0, -0.139, 5.7), (15.16, 0.215, 2.4), (0xE3B082, "wood"))

    for side in [-1, 1]:
        box((side * 7.58, 2.95, 0), (0.16, 5.9, 9.1), 0xFBEBE2, 0.018)
        box((side * 7.45, 0.12, 0), (0.11, 0.24, 9), milk)
    for left, right in [(-7.6, -1.34), (2.03, 7.6)]:
        box(((left + right) / 2, 2.95, -4.57), (right - left, 5.9, 0.15), 0xFFF6E8)
        box(((left + right) / 2, 0.1, -4.45), (right - left, 0.2, 0.1), milk)
    box((0.345, 5.32, -4.57), (3.37, 1.16, 0.15), 0xFFF6E8)
    group("Abendblau")
    for w, h, l, c in [
        (9.6, 0.01, 5.13, 0x12244C),
        (9.52, 0.021, 5.05, 0x405987),
        (9.46, 0.029, 4.99, 0x17345C),
        (9.38, 0.035, 4.91, 0x1D3B64),
    ]:
        box((0, h, 1.25), (w, 0.023, l), (c, "cloth"), 0.01)
    for sign in [-1, 1]:
        for i in range(86):
            box(
                (-4.55 + i * 0.107, 0.0485, 1.25 + sign * 2.412),
                (0.05, 0.005, 0.013),
                0x6681A5,
                0,
            )
        for i in range(45):
            box(
                (sign * 4.64, 0.0485, -1.12 + i * 0.107),
                (0.013, 0.005, 0.05),
                0x6681A5,
                0,
            )
    for i in range(270):
        x = rng.uniform(-4.56, 4.56)
        z = rng.uniform(-1.1, 3.62)
        box(
            (x, 0.048, z),
            (rng.uniform(0.016, 0.052), 0.003, 0.009),
            rng.choice([0x274670, 0x153156]),
            0,
        )
    group("Terrassentuer")
    box((0.345, 2.4, -5.24), (4.55, 5.3, 0.09), (0xA6E3FC, "sky"))
    oval((1.11, 3.65, -5.13), (0.67, 0.67, 0.085), (0xFFEDAB, "glow"), n=28)
    for cx, cy in [(-0.55, 3.65), (0.58, 2.9), (1.72, 3.02)]:
        for i in range(3):
            oval(
                (cx + 0.24 * i, cy + (i % 2) * 0.088, -5.11),
                (0.6, 0.32, 0.09),
                (white, "sky"),
            )
    for i in range(19):
        x = -1.75 + i * 0.239
        h = 1.2 + 0.65 * cos(x * 2.8) + rng.random() * 0.32
        oval(
            (x, 0.22, -4.97),
            (0.97, h * 2, 0.24),
            rng.choice([0x79C4A4, 0x98C47D, 0x60B58A]),
            n=18,
        )
    for i in range(14):
        box((-1.68 + 0.304 * i, 0.4, -4.72), (0.236, 0.92, 0.07), milk)
    for y in [0.25, 0.69]:
        box((0.35, y, -4.63), (4.4, 0.09, 0.07), milk)
    for x in [-1.34, 0.35, 2.04]:
        box((x, 2.4, -4.37), (0.15, 4.8, 0.22), white, 0.027)
    for y in [0.078, 4.72]:
        box((0.35, y, -4.37), (3.5, 0.15, 0.22), milk)
    for i in range(7):
        box((0.35, 4.53 - i * 0.091, -4.55), (3.33, 0.072, 0.088), 0xD6E0E6, 0.016)
    for x in [0.21, 0.49]:
        box((x, 1.68, -4.22), (0.059, 0.54, 0.092), honey)
    heart(0.35, 1.73, -4.125, 0.37, pink)
    for x, y, s in [
        (-0.91, 1.5, 0.16),
        (-0.78, 1.73, 0.11),
        (1.7, 2.11, 0.16),
        (1.46, 1.88, 0.085),
    ]:
        star(x, y, -4.39, s, gold)


def cushion(x, printed):
    group("Kissen.Muster" if printed else "Kissen.Wolke", (x, 1.94, -3.77))
    c = 0xFFEFDA if printed else 0xFFFCF6

    def point(a, t):
        u, v = cos(a), sin(a)
        corner = 1 + 0.09 * sin(2 * a) ** 2 + 0.035 * sin(5 * a)
        rho = (1 + cos(t)) / 2
        return V(
            (
                x + u * (0.107 + 0.31 * rho * corner),
                1.94 + 0.111 * sin(t),
                -3.77 + v * (0.068 + 0.256 * rho * corner),
            )
        )

    rows = [[point(tau * i / 48, tau * j / 16) for i in range(48)] for j in range(17)]
    rings(rows, (c, "cloth"), True, False)
    for t in (0, pi):
        pipe(
            [point(tau * i / 52, t) for i in range(53)],
            0.009,
            cream if printed else shell,
            6,
        )
    if printed:
        for i in range(16):
            p = point(tau * i / 16, 1.57) + V((0, 0.001, 0))
            if i % 4 == 0:
                for j in range(5):
                    oval(
                        p + V((sin(j * tau / 5) * 0.032, 0, cos(j * tau / 5) * 0.032)),
                        (0.043, 0.009, 0.038),
                        0xDB987D,
                        n=8,
                    )
                oval(p, (0.047, 0.015, 0.047), gold, n=8)
            else:
                oval(p, (0.026, 0.009, 0.026), 0xDCA098, n=8)


def loft():
    x = -3.85
    group("Hochbett")
    box((x, 1.625, -3), (4.6, 0.21, 2.4), milk, 0.045)
    for side in (-1, 1):
        for z in (-4.12, -1.86):
            px = x + side * 2.22
            box((px, 1.15, z), (0.15, 2.30, 0.16), white, 0.037)
            for y in (1.56, 2.12):
                oval((px, y, z + 0.08), (0.043, 0.043, 0.018), 0xB88968)
        for h in (1.84, 2.15):
            box((x + side * 2.22, h, -3), (0.11, 0.23, 2.21), milk)
    box((x, 2.0, -4.17), (4.59, 0.55, 0.13), milk, 0.036)
    for dx, w in [(0, 1.68), (-1.96, 0.5)]:
        box((x + dx, 2.0, -1.82), (w, 0.41, 0.13), milk, 0.036)
    # A little drawing folded over the rail.
    box((x, 1.975, -1.745), (0.54, 0.55, 0.01), white, 0.006)
    arch(x, 1.94, -1.721, 0.201, 0.026)
    for dx in [-0.20, 0.17]:
        heart(x + dx, 2.14, -1.718, 0.068, rose)
    group("Matratze", (x, 1.79, -3))
    box((x, 1.79, -3), (4.49, 0.12, 2.32), (0xF5A8BD, "cloth"), 0.058)
    for z in [-1.87, -4.13]:
        pipe([(x - 2.18, 1.804, z), (x + 2.18, 1.804, z)], 0.012, blush)
    for i in range(31):
        box((x - 2.10 + 0.14 * i, 1.851, -2.015), (0.078, 0.005, 0.014), shell, 0)
    cushion(-5.62, False)
    cushion(-2.10, True)
    group("Leiter")
    for s in (-1, 1):
        box((-5.15 + s * 0.452, 1.09, -1.64), (0.11, 2.16, 0.22), milk, 0.041)
    for i in range(5):
        h = 0.23 + i * 0.37
        box((-5.15, h, -1.64), (0.89, 0.115, 0.26), white, 0.024)
        box((-5.15, h + 0.058, -1.64), (0.78, 0.019, 0.213), 0x526078, 0.009)
        for dx in [-0.45, 0.45]:
            oval((-5.15 + dx, h, -1.526), (0.035, 0.035, 0.01), oak)
    group("Rutsche")
    slope = Matrix.Rotation(math.atan2(1.85, 3.44), 3, "X")
    length = math.hypot(1.85, 3.44)
    box((-2.45, 0.885, -0.08), (1.16, 0.1, length), (0xFFFBF4, "lacquer"), 0.035, slope)
    for sign in (-1, 1):
        box(
            (-2.45 + sign * 0.57, 0.993, -0.06),
            (0.093, 0.265, length + 0.02),
            milk,
            0.045,
            slope,
        )
        box(
            (-2.45 + sign * 0.57, 1.127, -0.002),
            (0.062, 0.017, length - 0.04),
            shell,
            0.007,
            slope,
        )
    group("Hoehle")
    box((x, 0.75, -4.29), (4.4, 1.5, 0.10), (0x53335F, "cloth"))
    box((x, 0.018, -3), (4.29, 0.10, 2.24), (0x946789, "cloth"), 0.046)
    for s in (-1, 1):
        box((x + s * 2.22, 0.76, -3), (0.12, 1.52, 2.2), (berry, "cloth"))
        box(
            (x + s * 1.53, 0.32, -3.9),
            (1.04, 0.55, 0.47),
            (blush if s > 0 else mint, "cloth"),
            0.19,
            s * 0.19,
        )
        heart(x + s * 1.53, 0.35, -3.645, 0.25, milk)
        for j in range(3):
            star(
                x + s * (0.36 + j * 0.38),
                0.66 + (0.15 if j % 2 else 0),
                -4.21,
                0.06 + j * 0.022,
                (gold, "glow"),
            )
    pipe(
        [
            (x + dx, 1.04 + 0.09 * dx * dx, -4.172)
            for dx in [i * 0.19 for i in range(-10, 11)]
        ],
        0.013,
        cream,
    )
    group("Vorhaenge")
    for s in [-1, 1]:
        # Four cloth panels leave a genuine square window open.
        xc = x + s * 1.495
        for dx, dy, w, h in [
            (-0.505, 0.78, 0.44, 1.5),
            (0.505, 0.78, 0.44, 1.5),
            (0, 0.31, 0.59, 0.56),
            (0, 1.34, 0.59, 0.38),
        ]:
            box((xc + dx, dy, -1.895), (w, h, 0.053), (berry, "cloth"), 0.025)
        for side in (-1, 1):
            box((xc + side * 0.29, 0.87, -1.86), (0.033, 0.61, 0.039), shell)
            box((xc, 0.87 + side * 0.29, -1.86), (0.60, 0.033, 0.039), shell)
        box((xc, 0.055, -1.861), (1.47, 0.05, 0.038), shell)
        for j in range(5):
            dx = 0.68 + j * 0.038
            pipe(
                [
                    (x + s * dx, 0.09, -1.793 + j * 0.016),
                    (x + s * (0.85 + j * 0.018), 0.72, -1.785 + j * 0.016),
                    (x + s * (0.54 + j * 0.075), 1.51, -1.8 + j * 0.011),
                ],
                [0.058, 0.046, 0.066],
                (pink if j % 2 else rose, "cloth"),
                10,
            )
        pipe(
            [
                (x + s * 0.655, 0.076, -1.738),
                (x + s * 0.795, 0.72, -1.73),
                (x + s * 0.49, 1.49, -1.733),
            ],
            0.018,
            shell,
        )
        box((x + s * 0.892, 0.73, -1.675), (0.28, 0.071, 0.062), cream, 0.027, s * 0.07)
        heart(x + s * 0.88, 0.732, -1.62, 0.106, gold)
    # Stitch the curtains and tie-backs.
    for sign in (-1, 1):
        for i in range(19):
            box(
                (x + sign * 1.099, 0.14 + i * 0.069, -1.858),
                (0.013, 0.031, 0.011),
                blush,
                0,
            )
    group("Wanduhr")
    for d, z, col in [(0.65, -4.404, blue), (0.56, -4.372, white)]:
        oval((-2.04, 3.85, z), (d, d, 0.088), col, n=28)
    for i in range(12):
        t = tau * i / 12
        oval(
            (-2.04 + sin(t) * 0.235, 3.85 + cos(t) * 0.235, -4.319),
            (0.032, 0.032, 0.018),
            plum,
        )
    pipe(
        [(-2.16, 3.977, -4.303), (-2.04, 3.85, -4.303), (-1.899, 3.911, -4.303)],
        0.014,
        ink,
    )
    paper(-5.59, 3.77, -4.416, 0.81, 1.02, "owl")
    paper(-4.52, 3.65, -4.416, 0.89, 0.82, "rainbow")
    paper(-3.45, 3.82, -4.416, 0.79, 0.96, "rabbit")
    # A calendar made of coloured paper squares, without names or dates.
    box((-5.68, 4.91, -4.424), (0.86, 0.78, 0.06), navy)
    for i in range(30):
        box(
            (-6.017 + i % 6 * 0.135, 4.65 + i // 6 * 0.132, -4.381),
            (0.126, 0.119, 0.017),
            shell if i % 7 == 0 else milk,
            0.002,
        )


def castle():
    x, z = 4.05, -1.95

    def pos(a, h, r=1.67):
        return V((x + r * sin(a), h, z + r * cos(a)))

    def panel(start, end, h1, h2, r, c, top=None, n=9):
        def row(h, radius):
            return [pos(start + (end - start) * i / n, h, radius) for i in range(n + 1)]

        rows = [
            row(h1, r - 0.014),
            row(h1, r + 0.014),
            row(h2, (top if top else r) + 0.014),
            row(h2, (top if top else r) - 0.014),
        ]
        verts = [p for row in rows for p in row]
        faces = []
        for i in range(4):
            for j in range(n):
                b = i * (n + 1) + j
                k = (i + 1) % 4 * (n + 1) + j
                faces.append((b, b + 1, k + 1, k))
        faces.extend(
            [(0, n + 1, 2 * (n + 1), 3 * (n + 1)), (n, 4 * n + 3, 3 * n + 2, 2 * n + 1)]
        )
        mesh(verts, faces, c)

    group("Schloss")
    rings(
        [[pos(i * tau / 72, y, 1.747) for i in range(72)] for y in [0.002, 0.059]],
        (0xD35279, "cloth"),
    )
    for i in range(3, 18):
        step = tau / 20
        a = i * step
        if i in (3, 17):
            group("Eingang." + str(i))
        else:
            if i == 4:
                group("Zeltstoff")
        for bottom, top, col in [
            (0, 0.33, rose),
            (0.33, 0.39, shell),
            (0.39, 0.55, pink),
            (0.55, 1.27, 0xFFC7D7),
            (1.27, 1.32, rose),
            (1.32, 1.66, blush),
            (1.66, 1.69, rose),
            (1.69, 1.97, shell),
        ]:
            panel(a - step / 2, a + step / 2, bottom, top, 1.67, (col, "cloth"), n=4)
        for j in range(7):
            for k in range(4):
                t = a + (k - 1.5 + 0.43 * (j % 2)) * 0.066
                for r in [1.651, 1.688]:
                    oval(
                        pos(t, 0.65 + j * 0.091, r),
                        (0.028, 0.028, 0.028),
                        pink if j % 2 else milk,
                        n=6,
                    )
        for r in (1.648, 1.694):
            points = [
                (-0.093, -0.061),
                (-0.116, 0.068),
                (-0.052, 0.008),
                (0, 0.112),
                (0.056, 0.013),
                (0.118, 0.068),
                (0.09, -0.061),
            ]
            path = [pos(a + dx, 1.476 + dy, r) for dx, dy in points]
            mesh(
                path + [pos(a, 1.45, r)],
                [(7, j, (j + 1) % 7) for j in range(7)],
                rose,
            )
        if i % 3 == 0:
            pipe(
                [pos(a - step / 2, 0, 1.653), pos(a - step / 2, 1.96, 1.653)],
                0.015,
                berry,
            )
    group("Zeltdach")
    for i in range(20):
        a, b = (i - 0.5) * tau / 20, (i + 0.5) * tau / 20
        panel(
            a,
            b,
            1.933,
            3.29,
            1.826,
            (0xF57AA5 if i % 2 else 0xFF93AD, "cloth"),
            0.045,
            6,
        )
        pipe([pos(a, 1.935, 1.834), pos(a, 3.312, 0.044)], 0.012, blush)
        panel(a, b, 1.84, 1.956, 1.823, (shell, "cloth"), n=6)
        mid = (a + b) / 2
        for k in [-1, 0, 1]:
            oval(pos(mid + k * 0.079, 1.82, 1.827), (0.047, 0.054, 0.047), gold, n=8)
        if i % 2 == 0:
            heart_pos = pos(mid, 2.29, 1.385)
            oval(heart_pos, (0.126, 0.105, 0.126), cream)
    for sign in [-1, 1]:
        a = sign * pi / 4
        pipe([pos(a, 0.056), pos(a, 1.91)], 0.052, 0xB7D870, 10)
        for j in range(3):
            pipe(
                [
                    pos(a + sign * (0.063 * j), 0.05),
                    pos(a + sign * (0.10 + j * 0.05), 0.86),
                    pos(a + sign * 0.058 * j, 1.92),
                ],
                [0.097, 0.071, 0.124],
                (rose if j % 2 else pink, "cloth"),
                10,
            )
        oval(pos(a + sign * 0.14, 0.87, 1.72), (0.415, 0.13, 0.23), shell)
    oval((x, 3.31, z), (0.25, 0.25, 0.25), gold)
    star(x, 3.535, z, 0.215, gold)


def butterfly(x, y, z):
    for side in (-1, 1):
        for size, dy, angle in [(1, 0.18, 0.94), (0.71, -0.28, 2.1)]:
            center = V((x, y, z))
            spin = rot(-angle * side)
            for i, c in enumerate([plum, berry, rose, 0xFFAC5F, 0xFFDF8F]):
                p = center + spin @ V((0, 0.665 * size, 0.017 * i))
                oval(
                    p,
                    ((0.87 - i * 0.132) * size, (1.49 - i * 0.136) * size, 0.105),
                    c,
                    spin,
                    24,
                )
            for i in [-1, 0, 1]:
                path = [
                    center + spin @ V((0.15 * i, 0.25 * size, 0.135)),
                    center + spin @ V((0.25 * i, 0.71 * size, 0.137)),
                    center + spin @ V((0.19 * i, 1.18 * size, 0.04)),
                ]
                pipe(path, 0.014, berry)
            for j in range(5):
                t = j * 0.58 - 1.1
                oval(
                    center
                    + spin
                    @ V((0.36 * sin(t) * size, (0.67 + 0.653 * cos(t)) * size, 0.086)),
                    (0.056, 0.056, 0.046),
                    shell,
                )
        pipe(
            [
                (x, y + 0.32, z + 0.136),
                (x + side * 0.096, y + 0.58, z + 0.147),
                (x + side * 0.18, y + 0.643, z + 0.154),
            ],
            0.012,
            ink,
        )
        oval((x + side * 0.18, y + 0.643, z + 0.154), (0.062, 0.062, 0.047), gold)
    for i, c in enumerate([berry, plum, gold, rose, plum]):
        oval((x, y - 0.35 + i * 0.163, z + 0.163), (0.189, 0.21, 0.168), c)


def teddy(x, y, z):
    facets = [
        (c, "crystal")
        for c in [0xFCB7CA, 0xFFDDBC, 0xC3ACFC, 0x93D4FF, 0xFF8AC8, 0xFFCEF0, 0x99DEEF]
    ]
    for dx, dy, d in [
        (0, 0.36, 0.606),
        (0, 0.742, 0.627),
        (-0.249, 0.979, 0.214),
        (0.249, 0.979, 0.214),
        (-0.244, 0.162, 0.322),
        (0.244, 0.162, 0.322),
        (-0.282, 0.475, 0.231),
        (0.282, 0.475, 0.231),
    ]:
        oval(
            (x + dx, y + dy, z + 0.09 * (dy < 0.55)),
            (d, d, d * 0.833),
            facets,
            n=10,
            soft=False,
        )
    for dx in [-0.11, 0.11]:
        oval((x + dx, y + 0.778, z + 0.26), (0.062, 0.069, 0.04), ink)
    oval((x, y + 0.704, z + 0.257), (0.168, 0.108, 0.088), shell)
    oval((x, y + 0.718, z + 0.304), (0.068, 0.053, 0.035), ink)
    heart(x, y + 0.427, z + 0.353, 0.545, (0xED0036, "crystal"))


def sides():
    group("Regal")
    x = 4.615
    box((x, 1.69, -4.41), (4.36, 3.38, 0.078), 0xA38382)
    for i in range(5):
        box((x - 2.14 + i * 1.07, 1.71, -4.063), (0.088, 3.42, 0.714), white)
    for i in range(4):
        box((x, 0.065 + i * 1.105, -4.063), (4.43, 0.107, 0.727), milk)
    for i in range(4):
        for j in range(3):
            cx = x + (i - 1.5) * 1.07
            h = 0.117 + j * 1.105
            if (i + j) % 3:
                c = [0xE9997E, 0x91B7BD, 0xDAA470, 0x81B3C5, 0xED9FAE][(i + j) % 5]
                box((cx, h + 0.412, -4.012), (0.923, 0.82, 0.59), (c, "cloth"), 0.064)
                box((cx, h + 0.616, -3.703), (0.301, 0.094, 0.035), cream, 0.016)
                box((cx, h + 0.62, -3.676), (0.203, 0.051, 0.041), plum)
                for k in range(6):
                    box(
                        (cx - 0.357 + 0.136 * k, h + 0.095, -3.711),
                        (0.073, 0.018, 0.02),
                        milk,
                        0.004,
                    )
            else:
                for k in range(6):
                    height = rng.uniform(0.51, 0.89)
                    xx = cx - 0.384 + 0.149 * k
                    box(
                        (xx, h + height * 0.5, -4.0),
                        (0.142, height, 0.481),
                        rainbow[(k + i) % 6],
                        0.016,
                    )
                    for dh in [0.069, 0.127]:
                        box((xx, h + dh, -3.752), (0.108, 0.025, 0.018), cream, 0)
    group("Nachtlicht")
    teddy(2.932, 3.418, -4.0)
    group("Wandschmuck")
    # Keepsakes between the lamp and the paper tree.
    for i, c in enumerate([blue, sea, rose, gold]):
        xx = 3.62 + i * 0.206
        box((xx, 3.58, -3.872), (0.162, 0.272, 0.214), c, 0.041)
        star(xx, 3.583, -3.752, 0.060, cream)
    paper(5.58, 3.782, -4.293, 0.542, 0.628, "strawberry")
    paper(4.847, 3.791, -4.293, 0.527, 0.581, "flowers")
    butterfly(4.916, 4.562, -4.281)
    paper(2.906, 4.93, -4.41, 0.84, 0.9, "rainbow")
    for i in range(7):
        oval(
            (6.28 + 0.18 * sin(i * 2.7), 3.75 + i * 0.095, -4.011),
            (0.267, 0.26, 0.23),
            pink if i % 2 else shell,
        )
    box((6.28, 3.59, -4.014), (0.34, 0.32, 0.38), mint, 0.056)
    # A row of hand-cut paper butterflies continues around the reading corner.
    for i in range(8):
        xx = 6.56 + 0.199 * sin(i * 2.36)
        yy = 4.35 + i * 0.141
        for sign in (-1, 1):
            oval(
                (xx + 0.054 * sign, yy, -4.384),
                (0.111, 0.177, 0.024),
                rainbow[i % 6],
                -sign * 0.56,
            )
    # Side-wall furnishings occupy shallow alcoves beyond the playable floor.
    group("Kleiderschrank")
    box((-7.019, 2.2, -0.22), (0.94, 4.4, 4.28), (oak, "wood"), 0.056)
    for j in range(3):
        z = -1.60 + 1.40 * j
        box((-6.525, 2.2, z), (0.1, 4.26, 1.366), milk, 0.024)
        box((-6.422, 1.81, z + 0.47), (0.113, 0.65, 0.061), honey)
        for k in range(3):
            motif = [
                "strawberry",
                "rainbow",
                "rabbit",
                "owl",
                "flowers",
                "strawberry",
                "flowers",
                "rabbit",
                "rainbow",
            ][3 * j + k]
            first = len(groups[current][2])
            paper(0.0, 0.0, 0.0, 0.77, 0.84, motif)
            # Turn the drawings onto the wardrobe doors.
            spin = Matrix.Rotation(pi / 2, 3, "Z") @ Matrix.Rotation(
                0.072 * cos(k * 8 + j), 3, "Y"
            )
            for n in range(first, len(groups[current][2])):
                groups[current][2][n] = spin @ V(groups[current][2][n]) + V(
                    xyz((-6.458, 1.08 + 1.07 * k, z))
                )
    group("Maltisch")
    box((6.941, 1.091, -1.85), (1.2, 0.119, 2.577), milk, 0.059)
    for i in (-1, 1):
        for j in (-1, 1):
            box((6.94 + i * 0.484, 0.54, -1.85 + j * 1.18), (0.099, 1.09, 0.099), honey)
    for j in range(4):
        box(
            (6.83, 1.156 + j * 0.011, -1.86),
            (0.714, 0.01, 0.851),
            [blush, sky, cream, white][j],
            0.004,
            Matrix.Rotation(0.1 * j, 3, "Y"),
        )
    for j in range(2):
        zz = -2.75 + 1.81 * j
        box((6.861, 1.331, zz), (0.31, 0.377, 0.32), sea if j else pink, 0.094)
        for k in range(7):
            a = tau * k / 7
            pipe(
                [
                    (6.861, 1.32, zz),
                    (
                        6.861 + 0.15 * cos(a),
                        1.81 + 0.061 * sin(3 * a),
                        zz + 0.15 * sin(a),
                    ),
                ],
                0.025,
                rainbow[k % 6],
            )
    group("Kinderkueche")
    box((6.98, 0.65, 1.24), (1.016, 1.30, 2.72), 0x982E4B, 0.067)
    box((6.953, 1.32, 1.24), (1.18, 0.12, 2.8), milk, 0.045)
    box((7.377, 1.914, 1.24), (0.161, 1.31, 2.7), mint)
    box((6.974, 2.48, 1.24), (1.14, 0.11, 2.81), milk)
    for i in range(3):
        zz = 0.382 + i * 0.855
        box((6.441, 0.554, zz), (0.087, 0.908, 0.786), rose, 0.033)
        box((6.389, 0.56, zz), (0.03, 0.59, 0.63), navy if i == 1 else shell)
        oval((6.341, 1.151, zz), (0.093, 0.156, 0.156), gold)
        oval((6.908, 1.426, zz), (0.704, 0.078, 0.679), ink if i else blue)
        oval((6.924, 1.61, zz), (0.588, 0.401, 0.546), [sky, pink, cream][i])
        oval((6.924, 1.822, zz), (0.554, 0.086, 0.538), white)
        oval((6.924, 1.9, zz), (0.122, 0.108, 0.112), gold)
    group("Regenbogen")
    for i, c in enumerate(rainbow):
        r = 1.98 - i * 0.176
        pipe(
            [
                (7.354, 3.1 + r * sin(t), -1.13 - r * cos(t))
                for t in [pi * k / 28 for k in range(29)]
            ],
            0.076,
            c,
        )
    for s in [-1, 1]:
        for j in range(3):
            oval(
                (7.32, 3.1 + 0.12 * (j % 2), -1.13 + s * 1.62 + (j - 1) * 0.34),
                (0.21, 0.41, 0.69),
                white,
            )


def movable():
    # The origin sits at the floor so the cat can be nudged and rocked.
    home = V((-1.10, 0.048, -1.51))
    group("Holzkatze", home)

    def cat(x, y, z):
        return home + V((x, y, z))

    oval(cat(0, 0.5, 0), (0.46, 1.03, 0.403), (0xB46A3F, "wood"), n=20)
    oval(cat(0, 0.53, 0.112), (0.354, 0.888, 0.21), (honey, "wood"), n=20)
    oval(cat(0, 1.14, 0), (0.562, 0.509, 0.443), (oak, "wood"), n=20)
    for s in (-1, 1):
        pipe(
            [cat(0.158 * s, 1.244, 0), cat(0.223 * s, 1.607, 0.008)],
            [0.143, 0.016],
            ink,
            12,
        )
        oval(cat(0.131 * s, 0.102, 0.113), (0.204, 0.191, 0.248), 0x91482D)
        oval(cat(0.11 * s, 1.165, 0.192), (0.192, 0.193, 0.085), 0x392531)
        oval(cat(0.098 * s, 1.068, 0.217), (0.177, 0.133, 0.067), cream)
    oval(cat(0, 1.091, 0.267), (0.079, 0.067, 0.046), ink)
    box(cat(0, 0.911, 0.006), (0.443, 0.118, 0.383), (0xC1324D, "cloth"), 0.055)
    heart(*cat(0, 0.825, 0.224), 0.135, gold)
    for s in [-1, 1]:
        eye = cat(s * 0.107, 1.16, 0.238)
        group("Auge.L" if s < 0 else "Auge.R", eye, "Holzkatze")
        oval(eye, (0.078, 0.075, 0.035), sky)
        oval(eye + V((0, 0, 0.017)), (0.038, 0.065, 0.016), ink)
        oval(eye + V((0.016, 0.016, 0.026)), (0.019, 0.019, 0.017), white)
    mid = cat(0.31, 0.37, -0.09)
    group("Schwanz", mid, "Holzkatze")
    pipe(
        [
            mid + V((0, -0.29, 0)),
            mid,
            mid + V((-0.04, 0.23, 0)),
            mid + V((-0.113, 0.295, 0)),
        ],
        [0.053, 0.066, 0.059, 0.028],
        (oak, "wood"),
        12,
    )
    for i, (x, z) in enumerate([(3.94, 2.67), (4.5, 2.95), (4.15, 2.22), (-3.95, 2.5)]):
        p = V((x, 0.24, z))
        group("Klotz." + str(i + 1), p)
        box(p, (0.39, 0.39, 0.39), ([blush, gold, sea, pink][i], "wood"), 0.039)
        box(p + V((0, 0, 0.194)), (0.303, 0.303, 0.009), cream, 0.004)
        if i % 2:
            heart(x, 0.24, z + 0.212, 0.182, rose)
        else:
            star(x, 0.24, z + 0.211, 0.113, navy)
        oval(p + V((0, 0.197, 0)), (0.168, 0.011, 0.168), milk)


def swatches():
    # Tileable weave and long oak fibres, packed in the GLB and the .blend.
    import numpy as np

    images = {}
    noise = np.random.default_rng(83)
    y, x = np.mgrid[:256, :256] / 256

    def wave(v):
        return np.sin(tau * v)

    grain = noise.normal(0, 1, x.shape)
    stitch = wave(40 * x) * wave(40 * y)
    oakgrain = wave(
        29 * y + 0.44 * wave(2 * x + wave(4 * y)) + 0.2 * wave(6 * x + 4 * y)
    )
    cloud = wave(8 * x + wave(6 * y)) * 0.5 + wave(8 * y - wave(7 * x)) * 0.5
    for name, value in [
        ("Fleece", 0.89 + 0.072 * grain + 0.047 * cloud + 0.03 * stitch),
        (
            "Twill",
            0.79
            + 0.078 * grain
            + 0.14 * wave(48 * x + 5 * abs(wave(4 * y))) * wave(32 * y)
            + 0.069 * wave(63 * x),
        ),
        (
            "Hair",
            0.82
            + 0.097 * wave(39 * x + wave(2 * y))
            + 0.062 * wave(72 * x + wave(y))
            + 0.025 * grain,
        ),
        (
            "cloth",
            0.85
            + 0.058 * grain
            + 0.097 * stitch
            + 0.037 * cloud
            + 0.038 * wave(80 * x),
        ),
        (
            "wood",
            0.91
            + 0.017 * grain
            + 0.016 * oakgrain
            + 0.018 * wave(7 * y + wave(x))
            + 0.017 * wave(75 * y + wave(2 * x)),
        ),
    ]:
        image = bpy.data.images.new(name, 256, 256, alpha=False)
        pixels = np.ones((256, 256, 4), dtype="float32")
        pixels[:, :, :3] = np.clip(value[:, :, None], 0.5, 1.0)
        image.pixels.foreach_set(pixels.reshape(-1))
        image.update()
        if name in ("Fleece", "Twill", "Hair"):
            image.filepath_raw = str(OUT / (name + ".png"))
            image.file_format = "PNG"
            image.save()
        image.pack()
        images[name] = image
    for key, mat in materials.items():
        if isinstance(key, tuple) and key[1] in images:
            nodes = mat.node_tree.nodes
            tex = nodes.new("ShaderNodeTexImage")
            tex.location = (-640, 240)
            tex.image = images[key[1]]
            mix = nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs[0].default_value = 1
            mix.inputs[7].default_value = linear(key[0])
            mix.location = (-330, 250)
            mat.node_tree.links.new(tex.outputs["Color"], mix.inputs[6])
            mat.node_tree.links.new(
                mix.outputs[2], nodes.get("Principled BSDF").inputs["Base Color"]
            )


def export():
    objects = {}
    for name, (origin, parent, points, faces, colors, soft) in groups.items():
        data = bpy.data.meshes.new(name)
        data.from_pydata(points, [], faces)
        slots = {key: i for i, key in enumerate(dict.fromkeys(colors))}
        for key in slots:
            data.materials.append(paint(key))
        for poly, col, smooth in zip(data.polygons, colors, soft):
            poly.material_index = slots[col]
            poly.use_smooth = smooth
        bm = bmesh.new()
        bm.from_mesh(data)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        bm.to_mesh(data)
        bm.free()
        data.update()
        uv = data.uv_layers.new()
        for poly in data.polygons:
            axis = max(range(3), key=lambda j: abs(poly.normal[j]))
            a, b = [j for j in range(3) if j != axis]
            for i in poly.loop_indices:
                p = data.vertices[data.loops[i].vertex_index].co
                uv.data[i].uv = (p[a] * 0.91, p[b] * 0.91)
        obj = bpy.data.objects.new(name, data)
        bpy.context.collection.objects.link(obj)
        if parent:
            obj.parent = objects[parent]
        obj.location = xyz(origin - groups[parent][0] if parent else origin)
        obj["game_id"] = "zimmer." + name
        objects[name] = obj
    swatches()
    path = OUT / "Kinderzimmer.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        export_extras=True,
        export_animations=False,
        export_yup=True,
        export_cameras=False,
        export_lights=False,
    )
    # Editable preview lights stay in the authoring file. Bevy lights the same geometry in the game.
    scene = bpy.context.scene
    scene.world = bpy.data.worlds.new("Morgen")
    scene.world.color = (0.64, 0.52, 0.49)
    for p, power, size, col in [
        ((1, 6, 3), 620, 7, (1, 0.82, 0.71)),
        ((-4, 4, 0), 138, 4, (1, 0.91, 0.87)),
        ((4, 4, 0), 158, 4, (1, 0.78, 0.85)),
    ]:
        bpy.ops.object.light_add(type="AREA", location=xyz(p))
        lamp = bpy.context.object.data
        lamp.energy = power
        lamp.shape = "DISK"
        lamp.size = size
        lamp.color = col
    bpy.ops.object.camera_add(location=xyz((-0.74, 6.6, 12.85)))
    camera = bpy.context.object
    camera.rotation_euler = (
        (V(xyz((0, 1.58, -0.52))) - camera.location).to_track_quat("-Z", "Y").to_euler()
    )
    camera.data.lens = 30
    scene.camera = camera
    scene.render.resolution_x = 1440
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = 100
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 12
    scene.cycles.use_denoising = True
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(
        filepath=str(Path(__file__).with_name("Kinderzimmer.blend"))
    )


shell_room()
loft()
castle()
sides()
movable()
export()
