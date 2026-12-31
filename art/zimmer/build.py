"""Rebuild the bedroom with Blender -b --factory-startup --python art/zimmer/build.py.
Authoring coordinates follow the Bevy room (y up, +z towards the player).
Each furniture group becomes a multi-material mesh with a stable game_id.
Cloth, plush and the view from the window come from weich.py, the wooden cat
from katze.py.
The first word of a material names its surface, see src/world.rs.
"""

import math
import random
import sys
from math import cos, pi, sin, tau
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(ROOT / "art/spatial"))
import locations
import manifest
layout = locations.load("bedroom")["dimensions"]
import katze
import weich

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
# Surface of every colour that names none itself
stuff = "anstrich"


def paint(key):
    if key in materials:
        return materials[key]
    c, kind = key
    m = bpy.data.materials.new(f"{kind} {c:06x}")
    m.use_nodes = True
    shader = m.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = m.diffuse_color = linear(c)
    shader.inputs["Roughness"].default_value = {
        "lacquer": 0.34,
        "glasur": 0.2,
        "lack": 0.25,
        "anstrich": 0.45,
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


def group(name, surface="anstrich", at=(0, 0, 0), parent=None):
    global current, stuff
    current, stuff = name, surface
    groups[name] = [V(at), parent, [], [], [], [], []]


def mesh(verts, faces, c, soft=False, normals=None):
    at, _, points, polys, colors, smooth, bends = groups[current]
    start = len(points)
    points.extend(xyz(V(p) - at) for p in verts)
    bends.extend([None] * len(verts) if normals is None else map(xyz, normals))
    for i, face in enumerate(faces):
        polys.append(tuple(start + index for index in face))
        own = c[i % len(c)] if isinstance(c, list) else c
        colors.append(own if isinstance(own, tuple) else (own, stuff))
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
                segments=4 if r > 0.03 else 2,
                affect="EDGES",
                profile=0.5,
            )
        bm.verts.index_update()
        verts = [v.co.copy() for v in bm.verts]
        # The sides stay flat and only the edges bend the light.
        bends = None
        if r > 0:
            core = [size / 2 - r for size in d]
            bends = [
                V([x - max(-k, min(k, x)) for x, k in zip(v, core)]).normalized()
                for v in verts
            ]
        shapes[key] = (
            verts,
            [[v.index for v in face.verts] for face in bm.faces],
            bends,
        )
        bm.free()
    verts, faces, bends = shapes[key]
    R = rot(a)
    mesh(
        [V(p) + R @ v for v in verts],
        faces,
        c,
        normals=bends and [R @ n for n in bends],
    )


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


def oval(p, d, c, a=0, n=None, soft=True):
    R = rot(a)
    size = max(d)
    n = n or (10 if size < 0.05 else 16 if size < 0.16 else 24 if size < 0.45 else 36)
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
            20,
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
            (c, "filz"),
            10,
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
                (white, "filz"),
            )


def paper(x, y, z, w, h, motif):
    """A drawing with pieces of felt, fixed with a strip of tape"""
    global stuff
    before, stuff = stuff, "filz"
    drawing(x, y, z, w, h, motif)
    stuff = before


def owl(x, y, z, w, h):
    """Leonie's white owl on black paper. It has the measures of art/eule/build.py,
    which lets it out of the picture, and the lids there fit these eyes."""
    k = min(w, h) / 0.81

    def at(a, b, c):
        """From the feet of the owl to the sheet"""
        return (x + a * k, y + (b - 0.325) * k, z + c * k)

    def patch(a, b, c, size, paint, turn=0.0):
        oval(at(a, b, c), [n * k for n in size], paint, turn)

    def fold(points, paint):
        mesh([at(*p) for p in points], [tuple(range(len(points)))], paint)

    box((x, y, z), (w * 0.91, h * 0.93, 0.01), (0x302D46, "papier"), 0)
    # Sparse stars stay at the edge, outside the paint.
    for a, b, r in [
        (-0.29, 0.66, 0.011),
        (-0.17, 0.72, 0.007),
        (0.21, 0.70, 0.012),
        (0.31, 0.57, 0.007),
        (-0.32, 0.47, 0.006),
        (0.32, 0.31, 0.008),
        (-0.31, 0.21, 0.009),
        (-0.24, -0.06, 0.007),
        (0.13, -0.08, 0.010),
    ]:
        star(*at(a, b, 0.006), r * k, gold)
    twig = [(-0.34, 0.045), (-0.24, 0.012), (-0.10, -0.004), (0.06, -0.008), (0.18, 0.006), (0.33, 0.085)]
    pipe([at(a, b, 0.012) for a, b in twig], 0.011 * k, oak)
    for (a, b), (c, d) in [((0.12, -0.002), (0.32, -0.022)), ((-0.21, 0.006), (-0.27, 0.070)), ((0.25, 0.046), (0.255, 0.115))]:
        pipe([at(a, b, 0.012), at(c, d, 0.012)], 0.007 * k, oak)
    # Dabs of thick white paint around the outline
    for i in range(35):
        t = tau * i / 35
        up = sin(t)
        a, b = (0.196 + 0.022 * (up > 0)) * cos(t), 0.315 + 0.268 * up
        patch(a, b, 0.016, (0.075, rng.uniform(0.13, 0.21) * 0.52, 0.020), milk, -t + pi / 2)
    for side in (-1, 1):
        patch(side * 0.215, 0.235, 0.022, (0.088, 0.235, 0.022), 0xC9DDEB, -side * 0.12)
        for f in (-1, 0, 1):
            patch(side * 0.077 + 0.026 * f, 0.004 + 0.007 * abs(f), 0.034, (0.024, 0.062, 0.020), 0xE58A3A if f == 0 else 0xC8652F, -f * 0.6)
    patch(0, 0.240, 0.024, (0.40, 0.44, 0.030), white)
    patch(0, 0.440, 0.028, (0.43, 0.335, 0.034), white)
    for row in range(3):
        for i in range(4 - row % 2):
            a, b = (i - 1.5 + 0.5 * (row % 2)) * 0.054, 0.272 - 0.047 * row
            for side in (-1, 1):
                patch(a + side * 0.008, b + 0.006, 0.041, (0.007, 0.023, 0.007), 0xF1CD9A if row == 1 else 0xB5D2E6, -side * 0.85)
    # Two eyes that do not quite match
    for a, b, disc, dark in [(-0.079, 0.447, 0.077, 0.053), (0.081, 0.437, 0.081, 0.057)]:
        patch(a, b, 0.046, (disc * 2, disc * 2, 0.014), white)
        patch(a, b - 0.008, 0.055, (dark * 2, dark * 2, 0.022), ink)
        patch(a - dark * 0.30, b + dark * 0.26, 0.066, (dark * 0.5, dark * 0.56, 0.008), white)
        patch(a + dark * 0.28, b - dark * 0.42, 0.065, (dark * 0.24, dark * 0.26, 0.007), white)
    for side in (-1, 1):
        patch(side * 0.146, 0.372, 0.043, (0.052, 0.032, 0.012), 0xFFA79C)
    # A folded piece of orange paper
    left, right, tip, ridge = (-0.040, 0.404, 0.048), (0.041, 0.399, 0.048), (0.002, 0.324, 0.050), (0, 0.404, 0.080)
    fold([left, tip, ridge], 0xC8652F)
    fold([ridge, tip, right], 0xF0953C)
    fold([left, ridge, right], 0xF0953C)


def drawing(x, y, z, w, h, motif):
    box((x, y, z), (w, h, 0.017), (white, "papier"), 0.005)
    box((x, y + h / 2, z + 0.014), (w * 0.35, 0.063, 0.012), (cream, "papier"), 0, 0.08)
    z += 0.025
    s = min(w, h)
    if motif == "owl":
        owl(x, y, z, w, h)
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
                        [0.001, 0.004, 0.003, 0.001],
                        (0xC58F63, "wood"),
                        5,
                    )
            x += length
    group("Waende", "putz")
    box((0.0, 7.48, -4.57), (15.2, 3.18, 0.15), 0xFFF3E2)
    for side in (-1, 1):
        box((side * 7.58, 7.48, 0), (0.16, 3.18, 9.1), 0xFBE9DF)
        box((side * 7.58, 2.95, 0), (0.16, 5.9, 9.1), 0xFBE9DF, 0.018)
    for left, right in [(-7.6, -1.34), (2.03, 7.6)]:
        box(((left + right) / 2, 2.95, -4.57), (right - left, 5.9, 0.15), 0xFFF3E2)
    box((0.345, 5.32, -4.57), (3.37, 1.16, 0.15), 0xFFF3E2)
    wallpaper()
    group("Leisten")
    box((0.0, -0.139, 5.7), (15.16, 0.215, 2.4), (0xE3B082, "wood"))
    for y, h, d in [(5.847, 0.116, 0.107), (5.75, 0.05, 0.06)]:
        box((0.0, y, -4.51 + d / 2), (15.16, h, d), milk, 0.03)
        for side in (-1, 1):
            box((side * (7.52 - d / 2), y, 0), (d, h, 9.1), milk, 0.03)
    # Pink panelling with a white rail runs around the room.
    for side in (-1, 1):
        box((side * 7.485, 0.78, 0), (0.05, 1.56, 9.08), 0xFBC4D2, 0.01)
        for i in range(25):
            box((side * 7.45, 0.78, -4.36 + i * 0.363), (0.035, 1.40, 0.045), 0xFFD5DF, 0.016)
        box((side * 7.435, 1.57, 0), (0.13, 0.075, 9.08), milk, 0.03)
        box((side * 7.45, 0.12, 0), (0.11, 0.24, 9.08), milk, 0.03)
    for left, right in [(-7.5, -1.42), (2.11, 7.5)]:
        x, w = (left + right) / 2, right - left
        box((x, 0.78, -4.475), (w, 1.56, 0.05), 0xFBC4D2, 0.01)
        for i in range(int(w / 0.363)):
            box((left + 0.2 + i * 0.363, 0.78, -4.44), (0.045, 1.40, 0.035), 0xFFD5DF, 0.016)
        box((x, 1.57, -4.425), (w, 0.075, 0.13), milk, 0.03)
        box((x, 0.12, -4.44), (w, 0.24, 0.11), milk, 0.03)
    group("Terrassentuer")
    for x in [-1.34, 0.35, 2.04]:
        box((x, 2.4, -4.37), (0.15, 4.8, 0.22), white, 0.04)
    for y in [0.078, 4.72]:
        box((0.35, y, -4.37), (3.5, 0.15, 0.22), milk, 0.04)
    for x in (-0.495, 1.195):
        box((x, 1.02, -4.40), (1.56, 0.085, 0.10), white, 0.025)
        box((x, 3.32, -4.40), (1.56, 0.055, 0.08), white, 0.02)
        box((x, 0.58, -4.42), (1.56, 0.86, 0.06), white, 0.02)
        box((x, 0.58, -4.385), (1.26, 0.58, 0.04), 0xFFE3E8, 0.018)
        heart(x, 0.585, -4.36, 0.26, (pink, "filz"))
    for x in [0.21, 0.49]:
        box((x, 1.68, -4.22), (0.059, 0.54, 0.092), (honey, "wood"), 0.028)
    heart(0.35, 1.73, -4.125, 0.37, (pink, "glasur"))
    for x, y, s in [
        (-0.91, 1.5, 0.16),
        (-0.78, 1.73, 0.11),
        (1.7, 2.11, 0.16),
        (1.46, 1.88, 0.085),
    ]:
        star(x, y, -4.39, s, (gold, "glasur"))


def wallpaper():
    """Broad stripes and rows of pale butterflies, a few millimetres proud"""

    def lay(place, wide, taken):
        for i in range(int(wide / 0.62)):
            u = -wide / 2 + (i + 0.5) * 0.62
            if i % 2 and not taken(u, 3):
                mesh([place(u + a * 0.31, y, 0.002) for a, y in [(-1, 1.6), (1, 1.6), (1, 5.72), (-1, 5.72)]], [(0, 1, 2, 3)], 0xFFE9DE)
            for j in range(7):
                v = 1.98 + j * 0.62 + (0.31 if i % 2 else 0)
                if v > 5.6 or taken(u, v):
                    continue
                lean = 0.22 * sin(i * 2.1 + j * 1.3)
                for side in (-1, 1):
                    for size, angle in [(0.115, 0.85), (0.082, 2.2)]:
                        a = side * angle + lean
                        m = (sin(a) * size * 0.62, cos(a) * size * 0.62)
                        pts = []
                        for k in range(14):
                            t = tau * k / 14
                            q, w = cos(t) * size * 0.60, sin(t) * size * 0.36
                            pts.append(place(u + m[0] + q * sin(a) + w * cos(a), v + m[1] + q * cos(a) - w * sin(a), 0.004))
                        mesh(pts, [tuple(range(14))], 0xFFD2D6 if size > 0.1 else 0xFFDFCB)

    lay(lambda u, v, d: (u, v, -4.495 + d), 15.0, lambda u, v: -1.7 < u < 2.4)
    for s in (-1, 1):
        lay(lambda u, v, d: (s * (7.5 - d), v, -s * u), 9.0, lambda u, v: False)


def loft():
    x = layout["DEN"]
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
    group("Matratze", "filz", (x, 1.79, -3))
    box((x, 1.79, -3), (4.49, 0.12, 2.32), (0xF5A8BD, "cloth"), 0.058)
    for z in [-1.87, -4.13]:
        pipe([(x - 2.18, 1.804, z), (x + 2.18, 1.804, z)], 0.012, blush)
    for i in range(31):
        box((x - 2.10 + 0.14 * i, 1.851, -2.015), (0.078, 0.005, 0.014), shell, 0)
    group("Leiter")
    for s in (-1, 1):
        box((layout["LADDER"] + s * 0.452, 1.09, -1.64), (0.11, 2.16, 0.22), milk, 0.041)
    for i in range(5):
        h = 0.23 + i * 0.37
        box((layout["LADDER"], h, -1.64), (0.89, 0.115, 0.26), white, 0.024)
        box((layout["LADDER"], h + 0.058, -1.64), (0.78, 0.019, 0.213), (0x5C7FB5, "filz"), 0.009)
        for dx in [-0.45, 0.45]:
            oval((layout["LADDER"] + dx, h, -1.526), (0.035, 0.035, 0.01), oak)
    group("Rutsche")
    slope = Matrix.Rotation(math.atan2(layout["BED"], layout["RUN"]), 3, "X")
    length = math.hypot(layout["BED"], layout["RUN"])
    box((layout["SLIDE"], 0.885, -0.08), (1.16, 0.1, length), (0xFFF4F0, "lacquer"), 0.035, slope)
    # Hearts and stars are printed below the varnish.
    for i in range(7):
        u = -length / 2 + 0.42 + i * 0.52
        middle = V((layout["SLIDE"], 0.885, -0.08)) + slope @ V((0.13 * (-1) ** i, 0.0507, u))
        c = [0xFFB3C6, 0xFFD98C, 0xB9E6DA, 0xCBBCF3][i % 4]
        outline = []
        for k in range(30):
            t = tau * k / 30
            if i % 2:
                r = 0.17 * float(weich.star_reach(t))
                q = (sin(t) * r, cos(t) * r)
            else:
                y = 13 * cos(t) - 5 * cos(2 * t) - 2 * cos(3 * t) - cos(4 * t)
                q = (0.15 * sin(t) ** 3, 0.0094 * y)
            outline.append(middle + slope @ V((q[0], 0, -q[1])))
        mesh(outline, [tuple(range(30))], (c, "lacquer"))
    for sign in (-1, 1):
        box(
            (layout["SLIDE"] + sign * 0.57, 0.993, -0.06),
            (0.093, 0.265, length + 0.02),
            0xFFB9CB,
            0.045,
            slope,
        )
        box(
            (layout["SLIDE"] + sign * 0.57, 1.127, -0.002),
            (0.062, 0.017, length - 0.04),
            shell,
            0.007,
            slope,
        )
    group("Hoehle", "filz")
    box((x, 0.75, -4.29), (4.4, 1.5, 0.10), (0x53335F, "cloth"))
    box((x, 0.018, -3), (4.29, 0.10, 2.24), (0x946789, "plüsch"), 0.046)
    for s in (-1, 1):
        box((x + s * 2.22, 0.76, -3), (0.12, 1.52, 2.2), (berry, "cloth"))
        box(
            (x + s * 1.53, 0.32, -3.9),
            (1.04, 0.55, 0.47),
            (blush if s > 0 else mint, "plüsch"),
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
    group("Wanduhr", "glasur")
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
                box((cx, h + 0.412, -4.012), (0.923, 0.82, 0.59), (c, "strick"), 0.09)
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
                        (rainbow[(k + i) % 6], "papier"),
                        0.03,
                    )
                    for dh in [0.069, 0.127]:
                        box((xx, h + dh, -3.752), (0.108, 0.025, 0.018), (gold, "glasur"), 0)
    group("Nachtlicht", "filz")
    teddy(2.932, 3.418, -4.0)
    group("Wandschmuck", "filz")
    # Keepsakes between the lamp and the paper tree.
    for i, c in enumerate([blue, sea, rose, gold]):
        xx = 3.62 + i * 0.206
        box((xx, 3.58, -3.872), (0.162, 0.272, 0.214), c, 0.041)
        star(xx, 3.583, -3.752, 0.060, cream)
    paper(5.58, 3.782, -4.293, 0.542, 0.628, "strawberry")
    paper(4.847, 3.791, -4.293, 0.527, 0.581, "flowers")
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
    box((-7.019, 2.2, -0.22), (0.94, 4.4, 4.28), (0xD9A679, "wood"), 0.056)
    for j in range(3):
        z = -1.60 + 1.40 * j
        box((-6.525, 2.2, z), (0.1, 4.26, 1.366), milk, 0.024)
        box((-6.422, 1.81, z + 0.47), (0.113, 0.65, 0.061), (honey, "wood"), 0.03)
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
            box((6.94 + i * 0.484, 0.54, -1.85 + j * 1.18), (0.099, 1.09, 0.099), (honey, "wood"), 0.04)
    for j in range(4):
        box(
            (6.83, 1.156 + j * 0.011, -1.86),
            (0.714, 0.01, 0.851),
            ([blush, sky, cream, white][j], "papier"),
            0.004,
            Matrix.Rotation(0.1 * j, 3, "Y"),
        )
    for j in range(2):
        zz = -2.75 + 1.81 * j
        box((6.861, 1.331, zz), (0.31, 0.377, 0.32), (sea if j else pink, "glasur"), 0.094)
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
                (rainbow[k % 6], "lack"),
            )
    group("Kinderkueche")
    pot = "glasur"
    box((6.98, 0.65, 1.24), (1.016, 1.30, 2.72), 0x982E4B, 0.067)
    box((6.953, 1.32, 1.24), (1.18, 0.12, 2.8), milk, 0.045)
    box((7.377, 1.914, 1.24), (0.161, 1.31, 2.7), mint)
    box((6.974, 2.48, 1.24), (1.14, 0.11, 2.81), milk)
    for i in range(3):
        zz = 0.382 + i * 0.855
        box((6.441, 0.554, zz), (0.087, 0.908, 0.786), rose, 0.033)
        box((6.389, 0.56, zz), (0.03, 0.59, 0.63), navy if i == 1 else shell)
        oval((6.341, 1.151, zz), (0.093, 0.156, 0.156), (gold, pot))
        oval((6.908, 1.426, zz), (0.704, 0.078, 0.679), (ink if i else blue, pot))
        oval((6.924, 1.61, zz), (0.588, 0.401, 0.546), ([sky, pink, cream][i], pot))
        oval((6.924, 1.822, zz), (0.554, 0.086, 0.538), (white, pot))
        oval((6.924, 1.9, zz), (0.122, 0.108, 0.112), (gold, pot))
    group("Regenbogen", "strick")
    for i, c in enumerate(rainbow):
        r = 1.98 - i * 0.176
        pipe(
            [
                (7.354, 3.1 + r * sin(t), -1.13 - r * cos(t))
                for t in [pi * k / 28 for k in range(29)]
            ],
            0.090,
            c,
            14,
        )
    for s in [-1, 1]:
        for j in range(3):
            oval(
                (7.32, 3.1 + 0.12 * (j % 2), -1.13 + s * 1.62 + (j - 1) * 0.34),
                (0.30, 0.52, 0.72),
                (white, "plüsch"),
            )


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
    for name, (origin, parent, points, faces, colors, soft, bends) in groups.items():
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
        normals = []
        for poly in data.polygons:
            for i in poly.vertices:
                own = bends[i]
                if own is None:
                    own = data.vertices[i].normal if poly.use_smooth else poly.normal
                normals.append(tuple(own))
        uv = data.uv_layers.new()
        for poly in data.polygons:
            axis = max(range(3), key=lambda j: abs(poly.normal[j]))
            a, b = [j for j in range(3) if j != axis]
            for i in poly.loop_indices:
                p = data.vertices[data.loops[i].vertex_index].co
                uv.data[i].uv = (p[a] * 0.91, p[b] * 0.91)
        data.normals_split_custom_set(normals)
        obj = bpy.data.objects.new(name, data)
        bpy.context.collection.objects.link(obj)
        if parent:
            obj.parent = objects[parent]
        obj.location = xyz(origin - groups[parent][0] if parent else origin)
        obj["game_id"] = "zimmer." + name
        objects[name] = obj
    for obj in [*weich.all_pieces(), *katze.cat()]:
        obj["game_id"] = "zimmer." + obj.name
        # Their surfaces need no coordinates.
        obj.data.uv_layers.remove(obj.data.uv_layers[0])
        objects[obj.name] = obj
    for name in ("Auge.L", "Auge.R"):
        home = objects["Holzkatze"]
        objects[name].parent = home
        objects[name].location -= home.location
    swatches()
    path = OUT / "Kinderzimmer.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        export_extras=True,
        export_animations=False,
        export_yup=True,
        export_vertex_color="ACTIVE",
        export_cameras=False,
        export_lights=False,
    )
    manifest.sidecar(path)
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
sides()
export()
