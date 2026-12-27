"""Blender 5.3: construct Leonie in metres (front = -Y)."""

import math
import random
import sys
from math import cos, pi, sin
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))


import itertools

from export import export

rng = random.Random(2705)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
scene.frame_start, scene.frame_end = 1, 121
scene.unit_settings.system = "METRIC"


def paint(name, rgb, roughness=0.85):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    color = tuple(((v / 255 + 0.055) / 1.055) ** 2.4 for v in bytes.fromhex(rgb)) + (
        1.0,
    )
    mat.diffuse_color = color
    shader = mat.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = color
    shader.inputs["Roughness"].default_value = roughness
    return mat


def link(obj):
    scene.collection.objects.link(obj)
    return obj


class Model:
    def __init__(self):
        self.vertices, self.faces, self.colors, self.parts = [], [], [], {}
        self.part = None

    def add(self, vertices, faces, mat):
        start = len(self.vertices)
        self.vertices.extend(vertices)
        if self.part:
            self.parts.setdefault(self.part, []).extend(
                range(start, len(self.vertices))
            )
        for face in faces:
            self.faces.append(tuple(i + start for i in face))
            self.colors.append(mat)

    def mesh(self, name, key):
        data = bpy.data.meshes.new(name)
        data.from_pydata(self.vertices, [], self.faces)
        palette = list(dict.fromkeys(self.colors))
        for mat in palette:
            data.materials.append(mat)
        for face, color in zip(data.polygons, self.colors, strict=True):
            face.material_index = palette.index(color)
            face.use_smooth = True
        data.update()
        obj = link(bpy.data.objects.new(name, data))
        obj["game_id"] = key
        for part, indices in self.parts.items():
            obj.vertex_groups.new(name=part).add(indices, 1.0, "REPLACE")
        return obj

    def oval(self, center, radii, mat, tilt=0.0, n=20, rings=12, wobble=0.0):
        x, y, z = center
        a, b, c = radii
        vs = [(x - c * sin(tilt), y, z - c * cos(tilt))]
        fs = []
        for j in range(1, rings):
            t = pi * (j / rings - 0.5)
            for i in range(n):
                u = 2 * pi * i / n
                k = 1 + wobble * sin(5 * u + 3 * t) * cos(3 * u - 5 * t)
                dx, dz = a * cos(u) * cos(t) * k, c * sin(t) * k
                vs.append(
                    (
                        x + dx * cos(tilt) + dz * sin(tilt),
                        y + b * sin(u) * cos(t) * k,
                        z + dz * cos(tilt) - dx * sin(tilt),
                    )
                )
        vs.append((x + c * sin(tilt), y, z + c * cos(tilt)))
        for i in range(n):
            l, r = 1 + i, 1 + (i + 1) % n
            fs.append((0, r, l))
            for _ in range(rings - 2):
                fs.append((l, r, r + n, l + n))
                l, r = l + n, r + n
            fs.append((l, r, len(vs) - 1))
        self.add(vs, fs, mat)


def sweep(rows, mat):
    n = len(rows[0])
    faces = []
    for j in range(len(rows) - 1):
        for i in range(n):
            l, r = j * n + i, j * n + (i + 1) % n
            faces.append((l, r, r + n, l + n))
    faces.extend(
        [tuple(reversed(range(n))), tuple(range((len(rows) - 1) * n, len(rows) * n))]
    )
    mesh.add([p for row in rows for p in row], faces, mat)


def oval(*args, **kwargs):
    mesh.oval(*args, **kwargs)


def loft(rows, mat, pleat=0):
    rings = []
    for z, a, b, *offset in rows:
        x, y = offset or (0, 0)
        rings.append(
            [
                (
                    x + a * cos(t) * (1 + pleat * cos(12 * t)),
                    y + b * sin(t) * (1 + pleat * cos(12 * t)),
                    z,
                )
                for t in (i * pi / 32 for i in range(64))
            ]
        )
    sweep(rings, mat)


def strand(points, radii, mat, n=12):
    if isinstance(radii, list) and max(radii) < 0.003:
        n = min(n, 5)
    pts = list(map(Vector, points))
    rings = []
    axis = None
    for i, p in enumerate(pts):
        d = (pts[min(len(pts) - 1, i + 1)] - pts[max(i - 1, 0)]).normalized()
        if axis is None:
            axis = d.orthogonal()
        axis = (axis - d * axis.dot(d)).normalized()
        perp = d.cross(axis)
        r = radii[i] if isinstance(radii, list) else radii
        rings.append(
            [
                p + r * (cos(t) * axis + sin(t) * perp)
                for t in (2 * pi * j / n for j in range(n))
            ]
        )
    sweep(rings, mat)


def curve(points, r, mat):
    p, q, u, v = map(Vector, points)
    path = [
        p * (1 - t) ** 3 + 3 * q * t * (1 - t) ** 2 + 3 * u * t * t * (1 - t) + v * t**3
        for t in (j / 18 for j in range(19))
    ]
    strand(path, [max(0.00025, r * (sin(i * pi / 18) ** 0.4)) for i in range(19)], mat)


def star(x, y, z, r, mat):
    for i in range(2):
        oval((x, y, z), (r * 0.29, r * 0.22, r), mat, i * pi / 2, n=8, rings=6)


def heart(x, y, z, r, mat):
    for s in [-1, 1]:
        oval((x + s * r * 0.33, y, z), (r * 0.53, r * 0.35, r * 0.98), mat, s * 0.58)


def butterfly(x, y, z, r):
    for s in [-1, 1]:
        oval(
            (x + s * 0.52 * r, y, z + 0.38 * r),
            (0.43 * r, 0.18 * r, 0.81 * r),
            gold,
            s * 0.71,
        )
        oval(
            (x + s * 0.53 * r, y - 0.11 * r, z + 0.39 * r),
            (0.31 * r, 0.13 * r, 0.64 * r),
            aqua,
            s * 0.71,
        )
        oval(
            (x + s * 0.48 * r, y, z - 0.39 * r),
            (0.38 * r, 0.16 * r, 0.53 * r),
            pink,
            -s * 0.75,
        )
        oval((x + s * 0.68 * r, y - 0.24 * r, z + 0.56 * r), (r * 0.13,) * 3, white)
    oval((x, y - 0.16 * r, z), (0.14 * r, 0.14 * r, 0.59 * r), gold)


skin = paint("Honig", "efaf89", 0.67)
cheek = paint("Wangen", "e88b79")
lip = paint("Rosenholz", "a54550")
hair = paint("Kastanie dunkel", "482a26", 0.48)
lock = paint("Kakao", "62392b", 0.51)
shine = paint("Seidenglanz", "855039", 0.49)
iris = paint("Kastanie", "582f23", 0.28)
ink = paint("Tusche", "160f1a", 0.29)
white = paint("Porzellan", "fffaf3")
cream = paint("Vanille", "ffeed9")
pink = paint("Himbeere", "e76384")
blush = paint("Kirschblüte", "ff9ab6")
lilac = paint("Flieder", "a198fd")
navy = paint("Mitternacht", "35294b")
blue = paint("Tinte", "393058")
jeans = paint("Denim", "505188")
aqua = paint("Gletscher", "53e1e6", 0.28)
gold = paint("Honiggold", "ffbe4f", 0.3)
red = paint("Herzstein", "eb174c", 0.2)
violet = paint("Samt", "862873")
leather = paint("Leder", "703344")
mesh = Model()
mesh.part = "Head"
# Rounded cheeks taper to a small chin. Each facial detail sits on the same profile.
profile = [
    (0.852, 0.022, 0.034, 0, -0.041),
    (0.86, 0.064, 0.088, 0, -0.032),
    (0.883, 0.111, 0.128, 0, -0.023),
    (0.911, 0.140, 0.15, 0, -0.014),
    (0.95, 0.171, 0.166, 0, -0.007),
    (0.99, 0.181, 0.174, 0, -0.002),
    (1.04, 0.188, 0.18, 0, 0),
    (1.10, 0.188, 0.18, 0, 0),
    (1.16, 0.177, 0.155, 0, 0),
    (1.219, 0.123, 0.107, 0, 0),
    (1.255, 0.07, 0.07, 0, 0),
]


def bell(t):
    return math.exp(-t * t)


# Resample the profile with a cubic spline so the cheeks have no hard
# horizontal edges where the original contour sections meet.


def smooth_section(rows):
    points = [Vector((z, w, d, y)) for z, w, d, _, y in rows]
    for i, (a, b) in enumerate(itertools.pairwise(points)):
        prev = points[max(i - 1, 0)]
        nxt = points[min(i + 2, len(points) - 1)]
        step = (b.x - a.x) / 3
        start = a + (b - prev) * (step / (b.x - prev.x))
        end = b - (nxt - a) * (step / (nxt.x - a.x))
        for j in range(6):
            t = j / 6
            z, w, d, y = (
                a * (1 - t) ** 3
                + start * 3 * t * (1 - t) ** 2
                + end * 3 * t * t * (1 - t)
                + b * t**3
            )
            yield z, w, d, 0, y
    yield rows[-1]


profile = list(smooth_section(profile))


def relief(x, z):
    # The nose bridge, cheeks and eye sockets share one continuous surface.
    a = abs(x)
    return (
        0.011 * bell(x / 0.017) * bell((z - 0.998) / 0.045)
        + 0.017 * bell(x / 0.019) * bell((z - 0.969) / 0.017)
        + 0.008 * bell((a - 0.017) / 0.009) * bell((z - 0.965) / 0.009)
        + 0.008 * bell((a - 0.091) / 0.044) * bell((z - 0.972) / 0.040)
        - 0.005 * bell((a - 0.074) / 0.042) * bell((z - 1.024) / 0.022)
        + 0.004 * bell(x / 0.050) * bell((z - 0.919) / 0.015)
    )


def front(x, z):
    for a, b in itertools.pairwise(profile):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            w, d, _, y = [u + t * (v - u) for u, v in zip(a[1:], b[1:], strict=True)]
            return y - d * math.sqrt(max(0, 1 - (x / w) ** 2)) - relief(x, z)
    raise ValueError(z)


face_rows = []
skin_tones = []
for low, high in itertools.pairwise(profile):
    steps = max(1, round((high[0] - low[0]) / 0.004))
    for j in range(steps):
        z, w, d, _, y = [
            a + (b - a) * j / steps for a, b in zip(low, high, strict=True)
        ]
        row = []
        for i in range(144):
            t = i * pi / 72
            x = w * cos(t)
            toward = max(0, -sin(t))
            row.append((x, y + d * sin(t) - relief(x, z) * min(1, toward * 2), z))
            a = abs(x)
            blush_amount = (
                0.32 * bell((a - 0.104) / 0.046) * bell((z - 0.969) / 0.032)
                + 0.19 * bell(x / 0.027) * bell((z - 0.965) / 0.016)
                + 0.13 * bell((a - 0.074) / 0.046) * bell((z - 1.048) / 0.016)
            ) * toward
            shadow = 0.17 * bell((z - 1.153) / 0.032) + 0.13 * bell((z - 0.865) / 0.02)
            skin_tones.append(
                (
                    1 - shadow,
                    1 - blush_amount - shadow,
                    1 - blush_amount * 0.67 - shadow,
                    1,
                )
            )
        face_rows.append(row)
sweep(face_rows, skin)


def decal(x, z, w, h, depth, mat, tilt=0):
    # Curve the patch to the cheeks in place.
    start = len(mesh.vertices)
    oval((x, 0, z), (w, 0.002, h), mat, tilt, n=28, rings=12)
    for i in range(start, len(mesh.vertices)):
        a, b, c = mesh.vertices[i]
        mesh.vertices[i] = (a, b + front(a, c) - depth, c)


sides = [(-1, ".L"), (1, ".R")]
for s, side in sides:
    mesh.part = "Head"
    oval((s * 0.182, 0, 0.982), (0.034, 0.024, 0.044), skin, s * 0.18)
    oval((s * 0.193, -0.017, 0.983), (0.015, 0.01, 0.024), cheek)
    mesh.part = "Eye" + side

    # Almond-shaped opening, with the iris clipped by both lids.
    def eye_point(t, v):
        x = s * (0.074 + 0.045 * t)
        arch = (1 - t * t) ** 0.78
        z = 1.020 + 0.004 * t + arch * (0.024 * v if v > 0 else 0.015 * v)
        y = front(x, z) - 0.0025 - 0.007 * (1 - t * t) * (1 - v * v)
        return x, y, z

    vs, fs = [], []
    for i in range(41):
        t = 0.999 * (i / 20 - 1)
        for j in range(17):
            vs.append(eye_point(t, j / 8 - 1))
            if i and j:
                k = len(vs) - 1
                face = (k - 18, k - 1, k, k - 17)
                fs.append(face if s > 0 else face[::-1])
    mesh.add(vs, fs, white)
    for name, radius, depth in [
        (ink, 0.024, 0.0008),
        (iris, 0.0215, 0.0015),
        (ink, 0.014, 0.0021),
    ]:
        vs, fs = [], []
        for i in range(33):
            u = 0.999 * (i / 16 - 1)
            t = (u * radius - 0.003) / 0.045
            arc = (1 - t * t) ** 0.78
            center = 0.003 - 0.004 * t
            half = radius * math.sqrt(1 - u * u)
            lo, hi = max(-0.015 * arc, center - half), min(0.024 * arc, center + half)
            for j in range(13):
                h = lo + (hi - lo) * j / 12
                x, y, z = eye_point(t, h / arc / (0.024 if h > 0 else 0.015))
                vs.append((x, y - depth, z))
                if i and j:
                    k = len(vs) - 1
                    face = (k - 14, k - 1, k, k - 13)
                    fs.append(face if s > 0 else face[::-1])
        mesh.add(vs, fs, name)
    for dx, dz, r in [(-0.009, 0.012, 0.005), (0.008, -0.006, 0.002)]:
        x = s * 0.072 + dx
        t = (s * x - 0.075) / 0.045
        v = (dz - 0.004 * t) / (1 - t * t) ** 0.78 / (0.024 if dz > 0 else 0.015)
        _, y, z = eye_point(t, v)
        oval((x, y - 0.0028, z), (r, 0.0019, r), white, n=12, rings=6)
    points = []
    for i in range(25):
        x, y, z = eye_point(0.999 * (i / 12 - 1), 1)
        points.append((x, y - 0.002, z))
    strand(
        points, [0.00045 + 0.0031 * sin(pi * i / 24) ** 0.62 for i in range(25)], hair
    )
    # A few fine lashes near the outer corner.
    for i in range(3):
        x, y, z = eye_point(0.64 + i * 0.12, 1)
        strand(
            [
                (x, y - 0.003, z),
                (x + s * 0.004, y - 0.004, z + 0.002),
                (x + s * 0.008, y - 0.003, z + 0.006),
            ],
            [0.0012, 0.00085, 0.00015],
            hair,
            6,
        )
    mesh.part = "Lid" + side
    lid = []
    for i in range(19):
        x = s * (0.033 + 0.097 * i / 18)
        z = 1.023 - 0.009 * sin(pi * i / 18)
        lid.append((x, front(x, z) - 0.004, z))
    strand(lid, [0.001 + 0.0035 * sin(pi * i / 18) for i in range(19)], lock)
    mesh.part = "Brow" + side
    points = []
    for i in range(17):
        xx = s * (0.036 + i * 0.006)
        z = 1.076 + 0.014 * sin(pi * i / 16) - 0.006 * i / 16
        points.append((xx, front(xx, z) - 0.003, z))
    strand(
        points, [0.00055 + 0.0044 * (sin(i * pi / 16) ** 0.6) for i in range(17)], lock
    )
mesh.part = "Head"
for s in [-1, 1]:
    decal(s * 0.012, 0.960, 0.0031, 0.0013, 0.0001, cheek)
mesh.part = "Smile"
points = [
    (
        i * 0.0049,
        front(i * 0.0049, 0.919 + 0.014 * (i / 10) ** 2 + i * 0.00021) - 0.003,
        0.919 + 0.014 * (i / 10) ** 2 + i * 0.00021,
    )
    for i in range(-10, 11)
]
strand(points, [0.0007 + 0.0025 * sin(pi * i / 20) for i in range(21)], lip)
lower = [
    (x, y + 0.0005, z - 0.004 * sin(i * pi / 20)) for i, (x, y, z) in enumerate(points)
]
strand(
    lower,
    [0.0002 + 0.004 * sin(pi * i / 20) ** 2 for i in range(21)],
    paint("Lippenrosa", "db7974"),
)

mesh.part = "Mouth"
decal(0, 0.919, 0.025, 0.012, 0.002, lip)
decal(0, 0.914, 0.018, 0.005, 0.005, cheek)
mesh.part = "Head"
# Hairline sweeps up at the temples. A few sculpted locks sit over the cap.
rings = []
for j in range(21):
    row = []
    for i in range(80):
        a = i * pi / 40
        end = (
            2.38
            - 0.81 * (-sin(a))
            - 0.44 * sin(a) ** 2
            + 0.046 * sin(6 * a)
            + 0.028 * sin(11 * a)
        )
        t = end * (1 - j / 21)
        row.append(
            (
                0.213 * sin(t) * cos(a),
                0.018 + 0.205 * sin(t) * sin(a),
                1.061 + 0.223 * cos(t),
            )
        )
    rings.append(row)
sweep(rings, hair)
# Follow the hairline from the side part towards the ears, with tapered ends.
detail = random.Random(139)
for s in [-1, 1]:
    for layer in range(10):
        f = layer / 9
        path = [
            (-0.042 + 0.009 * f, -0.162 + 0.019 * f, 1.151 + 0.075 * f),
            (s * 0.072, -0.205 + 0.024 * f, 1.151 + 0.067 * f),
            (s * 0.173, -0.135 + 0.021 * f, 1.179 + 0.013 * f),
            (s * (0.180 + 0.020 * f), -0.063 + 0.019 * f, 1.007 + 0.045 * f),
        ]
        curve(path, 0.009 if layer in [0, 9] else 0.015, hair if layer % 5 else lock)
        for k in range(4):
            path_fine = [
                (
                    x + detail.uniform(-0.005, 0.005),
                    y - 0.013 - detail.uniform(0, 0.005),
                    z + detail.uniform(-0.007, 0.007),
                )
                for x, y, z in path
            ]
            curve(
                path_fine, detail.uniform(0.0003, 0.00095), [hair, lock, shine, hair][k]
            )
    for i in range(9):
        x = s * (0.164 + i * 0.003)
        curve(
            [
                (x, -0.100, 1.125),
                (x + s * 0.018, -0.095, 1.083),
                (x - s * 0.015, -0.086, 1.030),
                (x + s * 0.009, -0.072, 0.964 + detail.uniform(-0.042, 0.029)),
            ],
            0.0025 if i % 2 else 0.0012,
            lock if i % 3 else hair,
        )
mesh.part = "Spine"
oval((0, 0, 0.832), (0.062, 0.066, 0.094), skin)
for s, side in sides:
    mesh.part = "Hand" + side
    loft(
        [
            (0.435, 0.023, 0.016, s * 0.207, -0.014),
            (0.447, 0.032, 0.021, s * 0.207, -0.014),
            (0.464, 0.031, 0.023, s * 0.204, -0.012),
            (0.483, 0.024, 0.021, s * 0.201, -0.01),
            (0.506, 0.024, 0.02, s * 0.198, -0.009),
        ],
        skin,
    )
    # Four curved, graduated fingers and an opposed thumb on each palm.
    for i, length in enumerate([0.043, 0.047, 0.042, 0.034]):
        x = s * (0.186 + i * 0.014)
        strand(
            [
                (x, -0.013, 0.448),
                (x, -0.016, 0.435),
                (x - s * 0.002, -0.022, 0.447 - length * 0.74),
                (x - s * 0.004, -0.027, 0.447 - length),
                (x - s * 0.004, -0.028, 0.444 - length),
            ],
            [0.0088, 0.0082, 0.0074, 0.0057, 0.001],
            skin,
            10,
        )
    strand(
        [
            (s * 0.186, -0.017, 0.465),
            (s * 0.177, -0.027, 0.456),
            (s * 0.173, -0.035, 0.446),
            (s * 0.176, -0.04, 0.438),
        ],
        [0.014, 0.013, 0.010, 0.005],
        skin,
        12,
    )
common = mesh.mesh("Leonie", "leonie.body")
tint = common.data.color_attributes.new(name="Skin", type="FLOAT_COLOR", domain="POINT")
for i, slot in enumerate(tint.data):
    slot.color = skin_tones[i] if i < len(skin_tones) else (1, 1, 1, 1)
common.data.color_attributes.active_color = tint


def boot(s, side, witch):
    mesh.part = "Shin" + side
    x = s * 0.077
    material = navy if witch else blush
    sole = leather if witch else cream
    loft(
        [
            (0.001, 0.054, 0.084, x, -0.025),
            (0.007, 0.062, 0.093, x, -0.025),
            (0.026, 0.062, 0.094, x, -0.025),
            (0.031, 0.059, 0.093, x, -0.025),
        ],
        sole,
    )
    loft(
        [
            (0.027, 0.06, 0.092, x, -0.025),
            (0.052, 0.061, 0.092, x, -0.025),
            (0.076, 0.056, 0.076, x, -0.018),
            (0.09, 0.052, 0.059, x, -0.004),
            (0.153 if witch else 0.105, 0.053, 0.055, x, 0),
        ],
        material,
    )
    z = 0.149 if witch else 0.106
    loft(
        [
            (z - 0.014, 0.055, 0.057, x, 0),
            (z, 0.059, 0.059, x, 0),
            (z + 0.012, 0.055, 0.058, x, 0),
        ],
        gold if witch else cream,
    )
    if witch:
        star(x, -0.084, 0.086, 0.023, gold)
    else:
        for i in range(2):
            curve(
                [
                    (x - 0.036, -0.067 + i * 0.01, 0.07 + i * 0.014),
                    (x - 0.02, -0.102 + i * 0.016, 0.078 + i * 0.014),
                    (x + 0.02, -0.102 + i * 0.016, 0.078 + i * 0.014),
                    (x + 0.036, -0.067 + i * 0.01, 0.07 + i * 0.014),
                ],
                0.005,
                white,
            )


def clothes(witch):
    for s, side in sides:
        mesh.part = "Thigh" + side
        strand(
            [(s * 0.077, 0, 0.453), (s * 0.077, 0, 0.36), (s * 0.077, 0, 0.263)],
            [0.066, 0.061, 0.049],
            navy if witch else jeans,
            24,
        )
        oval((s * 0.077, 0, 0.263), (0.049,) * 3, navy if witch else jeans)
        mesh.part = "Shin" + side
        strand(
            [(s * 0.077, 0, 0.263), (s * 0.077, 0, 0.193), (s * 0.077, 0, 0.079)],
            [0.049, 0.049, 0.039],
            navy if witch else jeans,
            24,
        )
        boot(s, side, witch)
        # A continuous sleeve shares weights at the elbow. Articulating the
        # lower arm must not split the fabric or change the grip transform.
        mesh.part = "Arm" + side
        cloth = navy if witch else blush
        levels = [
            (0.806, 0.127, 0, 0.018),
            (0.794, 0.134, 0, 0.041),
            (0.770, 0.138, 0, 0.055),
            (0.746, 0.144, 0, 0.056),
            (0.724, 0.152, 0, 0.054),
            (0.710, 0.157, 0, 0.055),
            (0.704, 0.158, 0, 0.052),
            (0.682, 0.164, 0, 0.048),
            (0.654, 0.171, 0, 0.046),
            (0.642, 0.174, 0, 0.048),
            (0.632, 0.176, 0, 0.046),
            (0.621, 0.178, -0.001, 0.045),
            (0.613, 0.181, -0.002, 0.049),
            (0.591, 0.185, -0.003, 0.048),
            (0.56, 0.191, -0.005, 0.046),
            (0.539, 0.194, -0.007, 0.048),
            (0.523, 0.196, -0.008, 0.044),
            (0.516, 0.198, -0.009, 0.038),
            (0.490, 0.201, -0.010, 0.033),
        ]
        if witch:
            loft(
                [
                    (z, r * 0.74, r * 0.69, x * s, y)
                    for z, x, y, r in reversed(levels[4:])
                ],
                skin,
            )
            loft(
                [(z, r, r * 0.98, x * s, y) for z, x, y, r in reversed(levels[:7])],
                cloth,
                0.028,
            )
        else:
            loft(
                [(z, r, r * 0.97, x * s, y) for z, x, y, r in reversed(levels)],
                cloth,
                0.023,
            )
        mesh.part = "Fore" + side
        if not witch:
            loft(
                [
                    (0.482, 0.038, 0.036, s * 0.201, -0.01),
                    (0.486, 0.041, 0.039, s * 0.201, -0.01),
                    (0.516, 0.043, 0.041, s * 0.198, -0.008),
                    (0.525, 0.041, 0.039, s * 0.196, -0.008),
                ],
                pink,
                0.022,
            )
            for i in range(13):
                t = i * pi / 13
                strand(
                    [
                        (s * 0.201 + 0.041 * cos(t), -0.01 - 0.039 * sin(t), 0.486),
                        (s * 0.198 + 0.043 * cos(t), -0.008 - 0.041 * sin(t), 0.517),
                    ],
                    0.0011,
                    blush,
                    5,
                )
        if s == 1:
            radius = 0.033 if witch else 0.043
            for j in range(14):
                a = j * pi / 7
                oval(
                    (0.201 + radius * cos(a), -0.011 - radius * sin(a), 0.492),
                    (0.009,) * 3,
                    (aqua, pink, lilac, cream)[j % 4],
                    n=9,
                    rings=6,
                )
            heart(0.204, -radius - 0.019, 0.492, 0.022, pink)
            heart(0.204, -radius - 0.023, 0.492, 0.015, aqua)
    mesh.part = "Spine"
    loft(
        [
            (0.451, 0.145, 0.108),
            (0.522, 0.132, 0.096),
            (0.634, 0.123, 0.092),
            (0.735, 0.145, 0.099),
            (0.779, 0.129, 0.09),
            (0.812, 0.073, 0.064),
        ],
        blue if witch else blush,
    )


mesh = Model()
clothes(False)
loft(
    [
        (0.426, 0.147, 0.106),
        (0.44, 0.156, 0.114),
        (0.474, 0.151, 0.113),
        (0.495, 0.14, 0.106),
    ],
    pink,
)
oval((0, 0.069, 0.78), (0.17, 0.097, 0.083), pink)
for s in [-1, 1]:
    curve(
        [
            (s * 0.11, 0.013, 0.82),
            (s * 0.14, -0.066, 0.843),
            (s * 0.06, -0.12, 0.789),
            (0, -0.102, 0.77),
        ],
        0.026,
        pink,
    )
    curve(
        [
            (s * 0.043, -0.092, 0.797),
            (s * 0.032, -0.119, 0.768),
            (s * 0.052, -0.107, 0.724),
            (s * 0.043, -0.1, 0.691),
        ],
        0.005,
        cream,
    )
    oval((s * 0.043, -0.102, 0.692), (0.006, 0.006, 0.012), gold)
oval((0, -0.083, 0.541), (0.103, 0.023, 0.057), pink)
# Cat pocket with little stitched ears
for s in [-1, 1]:
    oval((s * 0.06, -0.087, 0.58), (0.022, 0.014, 0.032), pink, s * 0.42)
    oval((s * 0.039, -0.106, 0.546), (0.006, 0.004, 0.009), navy)
    for k in [-1, 1]:
        strand(
            [(s * 0.058, -0.104, 0.535), (s * 0.083, -0.101, 0.535 + 0.008 * k)],
            0.0018,
            cream,
        )
heart(0, -0.108, 0.53, 0.008, cream)
mesh.part = "Hair"
# Staggered S-waves meet the common crown. Each wisp follows its own
# lock all the way to the tip, so short hairs never stick out like bristles.
for i in range(-6, 7):
    phase = detail.uniform(0, 2 * pi)
    length = detail.uniform(0.49, 0.59)
    for j in range(7):
        line, radii = [], []
        spread = detail.uniform(-0.022, 0.022) if j else 0
        reach = length + detail.uniform(-0.025, 0.018)
        for k in range(23):
            t = k / 22
            x = (
                i * 0.028 * (0.82 + 0.38 * t)
                + 0.020 * sin(t * 2.7 * pi + phase) * t
                + spread
            )
            y = (
                0.149
                - 0.0017 * i * i
                + 0.041 * sin(pi * t)
                + 0.023 * sin(3 * pi * t + 0.38 * i)
            )
            z = 1.151 - reach * t + 0.009 * cos(t * 8 + phase)
            radius = 0.042 * (sin(pi * t) ** 0.54) * (1 - 0.32 * t)
            if j:
                y += radius * (1.07 if j % 2 else -0.96)
            line.append((x, y, z))
            radii.append(
                max(
                    0.00025,
                    radius
                    if not j
                    else (0.0013 + 0.0005 * (j % 3)) * sin(pi * t) ** 0.47,
                )
            )
        strand(
            line,
            radii,
            (lock if i % 4 == 0 else hair)
            if not j
            else [hair, lock, shine, hair, lock, hair, lock][j],
            12 if not j else 5,
        )
for s in [-1, 1]:
    for j in range(18):
        a = 0.168 + detail.uniform(-0.013, 0.018)
        curve(
            [
                (s * a, -0.031, 1.097),
                (s * (a + 0.06), -0.035, 0.964),
                (s * (a - 0.047), 0.035, 0.822),
                (s * (a + 0.048), -0.087, 0.653 + detail.uniform(-0.075, 0.079)),
            ],
            0.012 if j < 8 else 0.0015,
            [hair, lock, hair, lock, shine][j % 5],
        )
mesh.part = "Head"
day = mesh.mesh("Himbeerrosa", "leonie.day")
mesh = Model()
mesh.part = "Head"
spectrum = []
for base in [pink, blush, lilac, aqua, gold, violet, blue]:
    foil = base.copy()
    foil.name = "Paillette " + base.name
    foil.use_backface_culling = False
    bsdf = foil.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Metallic"].default_value = 0.41
    bsdf.inputs["Roughness"].default_value = 0.29
    spectrum.append(foil)
for s in [-1, 1]:
    curve(
        [
            (s * 0.207, -0.028, 1.035),
            (s * 0.216, -0.099, 1.21),
            (s * 0.128, -0.102, 1.279),
            (0, -0.087, 1.279),
        ],
        0.013,
        violet,
    )

    # Pinch the ribbon at the knot and roll its outer edge backwards.
    def wing(u, v):
        x = 0.014 + 0.209 * u - 0.033 * v * v * u
        z = 1.279 + 0.057 * u + v * (0.031 + 0.072 * u)
        y = (
            -0.13
            - 0.033 * sin(u * pi)
            + 0.029 * u * u
            + 0.013 * cos(v * 5.4 + u * 1.3) * (1 - 0.52 * u)
        )
        return Vector((s * x, y, z))

    rows = []
    for j in range(23):
        row = []
        for i in range(32):
            a = -s * 2 * pi * i / 32
            row.append(wing(j / 22, sin(a)) + Vector((0, 0.026 * (1 - cos(a)), 0)))
        rows.append(row)
    sweep(rows, violet)
    # A varied tilt breaks up the reflected highlights as the head moves.
    for i in range(15):
        u = (i + 0.45) / 15
        h = 0.031 + 0.072 * u
        count = round(2 * h / 0.012)
        for j in range(count):
            v = 2 * (j + detail.uniform(0.28, 0.72)) / count - 1
            q = wing(u, v) + Vector((0, 0.024 * (1 - math.sqrt(1 - v * v)) - 0.005, 0))
            tone = detail.choice([0, 0, 1, 2, 3, 4, 5, 5, 6, 6])
            mat = spectrum[tone]
            tilt = detail.uniform(-0.6, 0.6)
            off = Vector((0.008, 0, 0))
            along = Vector((0, 0.008 * sin(tilt), 0.008 * cos(tilt)))
            points = [q] + [
                q + off * cos(i * pi / 4) + along * sin(i * pi / 4) for i in range(8)
            ]
            mesh.add(points, [(0, i + 1, (i + 1) % 8 + 1) for i in range(8)], mat)
oval((0, -0.158, 1.278), (0.032, 0.026, 0.043), violet)
heart(0, -0.187, 1.278, 0.018, gold)
bow = mesh.mesh("Pailletten", "leonie.bow")
mesh = Model()
clothes(True)
mesh.part = "Spine"
loft([(0.38, 0.197, 0.159), (0.425, 0.177, 0.14), (0.545, 0.127, 0.097)], navy, 0.046)
loft([(0.382, 0.199, 0.161), (0.395, 0.194, 0.157)], pink, 0.046)
loft([(0.401, 0.191, 0.155), (0.414, 0.187, 0.152)], blue, 0.046)
for i in range(13):
    a = pi * i / 12
    star(
        0.181 * cos(a),
        -0.146 * sin(a),
        0.448 + 0.01 * (i % 2),
        0.011 if i % 2 else 0.016,
        blush,
    )
loft([(0.525, 0.14, 0.106), (0.57, 0.132, 0.102)], leather)
oval((0, -0.107, 0.547), (0.032, 0.011, 0.029), gold)
heart(0, -0.118, 0.548, 0.02, red)
# Front strap and side satchel
curve(
    [
        (-0.115, -0.06, 0.794),
        (-0.057, -0.132, 0.691),
        (0.045, -0.141, 0.607),
        (0.136, -0.074, 0.527),
    ],
    0.014,
    leather,
)
oval((0.135, -0.092, 0.491), (0.069, 0.034, 0.064), leather, 0.19)
oval((0.135, -0.11, 0.513), (0.067, 0.029, 0.04), violet, 0.19)
star(0.135, -0.141, 0.491, 0.017, gold)
for s in [-1, 1]:
    curve(
        [
            (s * 0.167, 0, 0.785),
            (s * 0.141, -0.102, 0.828),
            (s * 0.048, -0.126, 0.755),
            (0, -0.106, 0.763),
        ],
        0.027,
        pink,
    )
butterfly(0, -0.12, 0.764, 0.029)
mesh.part = "Cape"
rows = []
for j in range(17):
    t = j / 16
    row = []
    for i in range(41):
        u = (i - 20) / 20
        row.append(
            (
                u * (0.154 + 0.119 * t),
                0.073 + 0.165 * t - 0.083 * u * u + 0.013 * cos(u * 5 * pi) * t,
                0.798 - 0.424 * t + 0.029 * t * cos(u * pi * 3),
            )
        )
    rows.append(row)
# Two surfaces around a folded, scalloped hem.
sweep([list(reversed(r)) + [(x, y + 0.01, z) for x, y, z in r] for r in rows], pink)
strand([(x, y + 0.011, z + 0.01) for x, y, z in rows[-1]], 0.006, gold)
for i in [6, 14, 20, 26, 34]:
    x, y, z = rows[-3][i]
    star(x, y + 0.011, z, 0.017, blush)
mesh.part = "Head"
loft(
    [
        (1.164, 0.242, 0.217),
        (1.173, 0.309, 0.282),
        (1.185, 0.318, 0.293),
        (1.204, 0.29, 0.26),
        (1.226, 0.202, 0.191),
    ],
    navy,
)
loft(
    [
        (1.165, 0.246, 0.222),
        (1.171, 0.31, 0.285),
        (1.18, 0.32, 0.294),
        (1.186, 0.322, 0.296),
    ],
    pink,
)
loft(
    [
        (1.194, 0.207, 0.193),
        (1.249, 0.188, 0.169),
        (1.321, 0.14, 0.124, 0.012, 0),
        (1.392, 0.103, 0.089, 0.036, 0),
        (1.46, 0.069, 0.062, 0.07, 0.004),
        (1.502, 0.045, 0.045, 0.124, 0.007),
        (1.514, 0.021, 0.022, 0.17, 0.008),
    ],
    blue,
)
curve(
    [(0.127, 0, 1.474), (0.18, 0, 1.525), (0.217, 0, 1.506), (0.223, 0, 1.459)],
    0.029,
    blue,
)
# Piped, rose-lined brim and individual stitches on the felt.
for i in range(84):
    a = 2 * pi * i / 84
    strand(
        [(0.31 * cos(t), 0.286 * sin(t), 1.194) for t in (a, a + 0.046)],
        0.0021,
        blush,
        5,
    )

loft([(1.207, 0.21, 0.195), (1.25, 0.194, 0.175), (1.268, 0.181, 0.164)], pink)
loft([(1.255, 0.193, 0.173), (1.265, 0.184, 0.167)], gold)
butterfly(0.115, -0.163, 1.275, 0.068)
for x, y, z in [
    (-0.079, -0.115, 1.306),
    (0.026, -0.114, 1.342),
    (0.078, -0.069, 1.427),
    (-0.023, -0.082, 1.384),
]:
    star(x, y, z, 0.009, blush)
for s, side in sides:
    mesh.part = "Braid" + side
    oval((s * 0.169, 0.061, 0.966), (0.056, 0.067, 0.085), hair)
    # Three continuous locks alternately pass over and under one another.
    # The loose ends share the braid bone so they follow the running pose.
    for j in range(3):
        path, radii = [], []
        for n in range(79):
            t = n / 78
            a = t * 7.4 * pi + j * 2 * pi / 3
            x = s * (
                0.174 + 0.042 * sin(t * pi / 1.26) + 0.019 * sin(a) * (1 - 0.18 * t)
            )
            y = 0.035 - 0.177 * t + 0.013 * cos(a * 2)
            z = 0.973 - 0.346 * t
            path.append((x, y, z))
            radii.append(0.022 * (1 - 0.28 * t))
        strand(path, radii, hair if j != 1 else lock, 9)
        for k in range(2):
            line = [
                (a + 0.006 * k, b - r * 0.92, c)
                for (a, b, c), r in zip(path, radii, strict=True)
            ]
            strand(line, 0.0012, lock if j != 1 else shine, 5)
    x = s * (0.174 + 0.042 * sin(pi / 1.26))
    y, z = -0.142, 0.622
    for j in range(3):
        oval(
            (x, y, z - 0.007 * j),
            (0.033, 0.033, 0.007),
            [cream, lilac, cream][j],
            0.12 * j,
        )
    for j in range(8):
        offset = detail.uniform(-0.016, 0.016)
        curve(
            [
                (x + offset * 0.4, y, z),
                (x + offset, y - 0.01, z - 0.03),
                (x + offset * 1.6, y - 0.012, z - 0.089),
                (
                    x + offset * 0.64 + s * 0.034,
                    y - 0.016,
                    z - 0.115 + detail.uniform(-0.016, 0.018),
                ),
            ],
            0.012 if j < 4 else 0.005,
            hair if j % 3 else lock,
        )
# Give the brim an asymmetric, upturned fabric edge.
for i, (x, y, z) in enumerate(mesh.vertices):
    r = math.hypot(x, y)
    if 1.16 < z < 1.225 and r > 0.22:
        a = math.atan2(y, x)
        w = (r - 0.22) / 0.1
        mesh.vertices[i] = (
            x * (1 + 0.19 * w),
            y * (1 + 0.115 * w),
            z + w * (0.035 * sin(2 * a + 0.41) + 0.034 * cos(a) + 0.008),
        )
    elif z > 1.324 and x > 0:
        u = max(0, min(1, (z - 1.324) / 0.152))
        # Keep the existing hat-tip pivot and let the tip curl down.
        mesh.vertices[i] = (x + u * u * 0.041, y, z - u * max(0, x - 0.107) * 0.53)
witch = mesh.mesh("Mitternachtsblau", "leonie.witch")

rig = link(bpy.data.objects.new("Leonie.Rig", bpy.data.armatures.new("Zauberin")))
rig["game_id"] = "leonie.rig"
rig.select_set(True)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")


def joint(name, point, parent="Spine"):
    bone = rig.data.edit_bones.new(name)
    bone.head = point
    bone.tail = Vector(point) + Vector((0, 0, 0.053))
    if parent:
        bone.parent = rig.data.edit_bones[parent]


joint("Root", (0, 0, 0.444), None)
joint("Spine", (0, 0, 0.465), "Root")
joint("Head", (0, 0, 0.848))
joint("HatTip", (0.036, 0, 1.36), "Head")
joint("Hair", (0, 0.147, 1.023), "Head")
joint("Cape", (0, 0.074, 0.79))
joint("Smile", (0, -0.165, 0.916), "Head")
joint("Mouth", (0, -0.165, 0.916), "Head")
joint("PlushSocket", (0, -0.231, 0.41))
for s, side in sides:
    joint("Lid" + side, (s * 0.075, -0.166, 1.022), "Head")
    joint("Eye" + side, (s * 0.075, -0.166, 1.022), "Head")
    joint("Brow" + side, (s * 0.078, -0.166, 1.09), "Head")
    joint("Braid" + side, (s * 0.17, 0.06, 0.96), "Head")
    joint("Arm" + side, (s * 0.132, 0, 0.762))
    joint("Fore" + side, (s * 0.177, 0, 0.628), "Arm" + side)
    joint("Hand" + side, (s * 0.201, -0.01, 0.486), "Fore" + side)
    joint("Grip" + side, (s * 0.206, -0.013, 0.456), "Hand" + side)
    joint("Thigh" + side, (s * 0.077, 0, 0.444), "Root")
    joint("Shin" + side, (s * 0.077, 0, 0.263), "Thigh" + side)
bpy.ops.object.mode_set(mode="OBJECT")
for outfit in (day, witch):
    for _, side in sides:
        upper = outfit.vertex_groups["Arm" + side]
        fore = outfit.vertex_groups.get("Fore" + side) or outfit.vertex_groups.new(
            name="Fore" + side
        )
        for v in outfit.data.vertices:
            if not any(group.group == upper.index for group in v.groups):
                continue
            t = max(0, min(1, (0.665 - v.co.z) / 0.074))
            t = t * t * (3 - 2 * t)
            if t:
                upper.add([v.index], 1 - t, "REPLACE")
                fore.add([v.index], t, "REPLACE")
# Blend the crown into the floppy end without breaking the cone.
tip = witch.vertex_groups.new(name="HatTip")
head = witch.vertex_groups["Head"]
for v in witch.data.vertices:
    weight = max(0, min(1, (v.co.z - 1.325) / 0.121))
    if weight:
        tip.add([v.index], weight, "REPLACE")
        head.add([v.index], 1 - weight, "REPLACE")
for obj in [common, day, bow, witch]:
    obj.modifiers.new("Rig", "ARMATURE").object = rig
    obj.parent = rig
rig.animation_data_create()
bones = rig.pose.bones


# The elbow is the intersection of two spheres around shoulder and palm.
def hold(s, side):
    upper = Vector((s * 0.045, -0.134, 0))
    lower = Vector((s * 0.029, -0.172, 0.013))
    delta = Vector(
        (s * (0.168 * 0.44 - 0.132), 0.41 + 0.454 * 0.44 - 0.762, 0.231 + 0.06 * 0.44)
    )
    axis = delta.normalized()
    pole = Vector((s * 0.64, -1, 0))
    reach = (upper.length_squared - lower.length_squared + delta.length_squared) / (
        2 * delta.length
    )
    elbow = axis * reach + (pole - axis * pole.dot(axis)).normalized() * math.sqrt(
        upper.length_squared - reach**2
    )
    a = upper.rotation_difference(elbow)
    b = lower.rotation_difference(delta - elbow)
    for part, q in [("Arm", a), ("Fore", a.inverted() @ b)]:
        bones[part + side].rotation_euler = q.to_euler("XYZ")


def pose(
    lift=0,
    tilt=0,
    nod=0,
    turn=0,
    blink=1,
    smile=1,
    speak=0,
    brow=0,
    lean=0,
    step=0,
    knee=0,
    spread=0,
    wave=0,
    curl=0,
    sit=0,
    wind=0,
    carry=False,
    cast=0,
    flop=0,
):
    for bone in bones:
        bone.rotation_mode = "XYZ"
        bone.location = (0, 0, 0)
        bone.scale = (1, 1, 1)
        bone.rotation_euler = (0, 0, 0)
    bones["Root"].location.y = lift
    bones["Spine"].rotation_euler.x = lean
    bones["Head"].rotation_euler = (nod, turn, tilt)
    bones["HatTip"].rotation_euler = (flop * 0.41, flop * 0.21, flop)
    bones["Hair"].rotation_euler.x = wind * 0.51 + 0.10
    bones["Cape"].rotation_euler.x = wind * 0.71 + 0.05
    bones["Smile"].scale.x = smile
    bones["Mouth"].scale.y = max(0.003, speak)
    bones["Mouth"].location.z = 0 if speak else -0.025
    for s, side in sides:
        bones["Eye" + side].scale.y = blink
        bones["Eye" + side].location.z = -0.028 if blink < 0.3 else 0
        bones["Lid" + side].location.z = 0 if blink < 0.3 else -0.02
        bones["Brow" + side].location.y = brow
        bones["Braid" + side].rotation_euler = (
            0.11 * wind - 0.13 - 0.13 * s * step,
            0,
            s * (0.092 + 0.18 * wind),
        )
        bones["Thigh" + side].rotation_euler = (
            -sit - step * s - knee * 0.49,
            0,
            s * 0.044,
        )
        bones["Shin" + side].rotation_euler.x = knee + max(0, -step * s) * 0.8
        bones["Arm" + side].rotation_euler = (
            step * s * 0.93 - 0.35 * cast,
            0,
            s * spread,
        )
        bones["Fore" + side].rotation_euler.x = -0.13 - 0.45 * abs(step) - cast * 0.81
        if s == 1:
            bones["Arm" + side].rotation_euler.z += wave * 1.41
            bones["Fore" + side].rotation_euler.z = wave * 1.02 + curl
            bones["Hand" + side].rotation_euler.z = curl * 0.6
        if carry:
            hold(s, side)


def clip(name, keys):
    rig.animation_data.action = None
    for frame, params in keys:
        pose(**params)
        for b in rig.pose.bones:
            for attr in ["rotation_euler", "location", "scale"]:
                b.keyframe_insert(attr, frame=frame, group=b.name)
    action = rig.animation_data.action
    action.name = name
    action.use_fake_user = True
    track = rig.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, action)
    track.mute = True
    rig.animation_data.action = None


clip(
    "Idle",
    [
        (
            1 + i * 5,
            {
                "tilt": 0.063 * sin(t),
                "turn": 0.12 * sin(t),
                "lean": 0.016 * sin(t),
                "blink": 0.075 if i == 9 else 1,
                "wind": 0.06 + 0.05 * sin(t),
            },
        )
        for i in range(19)
        for t in [i * pi / 9]
    ],
)
clip(
    "Wave",
    [
        (1, {}),
        (9, {"wave": 0.8, "brow": 0.008}),
        *[
            (
                14 + i * 6,
                {
                    "wave": 1,
                    "curl": 0.31 * cos(i * pi),
                    "tilt": 0.12,
                    "smile": 1.16,
                    "brow": 0.009,
                    "blink": 0.06 if i == 3 else 1,
                },
            )
            for i in range(6)
        ],
        (53, {"wave": 0.52}),
        (63, {}),
    ],
)
clip(
    "Run",
    [
        (
            1 + i * 2,
            {
                "flop": 0.31 * sin(2 * t - 0.9) + 0.09 * cos(t),
                "lean": 0.14,
                "step": 0.86 * sin(t),
                "knee": 0.27 + 0.17 * cos(2 * t),
                "lift": 0.038 * sin(t) ** 2 - 0.014,
                "tilt": 0.04 * cos(t),
                "wind": 0.53 + 0.13 * sin(2 * t),
                "spread": 0.09,
            },
        )
        for i in range(13)
        for t in [i * pi / 6]
    ],
)
clip(
    "Jump",
    [
        (1, {}),
        (7, {"flop": -0.23, "lift": -0.068, "knee": 1.24, "lean": 0.24, "blink": 0.2}),
        (
            13,
            {
                "flop": -0.42,
                "lift": 0.131,
                "knee": 0.3,
                "spread": 1.39,
                "nod": -0.12,
                "speak": 0.71,
            },
        ),
        (
            19,
            {
                "flop": 0.19,
                "lift": 0.245,
                "knee": 0.83,
                "step": 0.38,
                "spread": 1.93,
                "wind": 0.68,
                "speak": 1,
                "brow": 0.008,
            },
        ),
        (
            25,
            {
                "flop": 0.42,
                "lift": 0.159,
                "knee": 0.66,
                "step": 0.23,
                "spread": 1.35,
                "wind": 0.81,
                "speak": 0.49,
            },
        ),
        (
            31,
            {
                "flop": -0.54,
                "lift": -0.038,
                "knee": 0.95,
                "lean": 0.13,
                "blink": 0.18,
                "wind": 0.32,
            },
        ),
        (35, {"flop": 0.26}),
        (40, {"flop": -0.11}),
        (45, {}),
    ],
)
clip(
    "Slide",
    [
        (1, {}),
        (9, {"sit": 0.63, "knee": 0.63, "lift": -0.026, "spread": 0.32}),
        (19, {"sit": 1.48, "knee": 0.06, "lift": -0.326, "spread": 1.24, "wind": 0.77}),
        *[
            (
                24 + i * 6,
                {
                    "sit": 1.54,
                    "knee": 0.1,
                    "lift": -0.36,
                    "lean": -0.08,
                    "tilt": 0.06 * cos(i),
                    "spread": 1.12 + 0.1 * sin(i),
                    "speak": 0.86 if i < 3 else 0,
                    "wind": 0.91 + 0.08 * sin(i),
                },
            )
            for i in range(7)
        ],
        (69, {"sit": 0.91, "lift": -0.1, "spread": 0.39}),
        (79, {}),
    ],
)
for hug in [False, True]:
    clip(
        "Hug" if hug else "Carry",
        [
            (
                1 + i * 3,
                {
                    "carry": True,
                    "lean": 0.035 * sin(t),
                    "tilt": 0.095 * sin(t),
                    "nod": (0.145 if hug else 0.067) * (1 - cos(t)),
                    "blink": 0.08 if (hug and 5 <= i <= 16) or i == 18 else 1,
                    "speak": 0.3 + 0.27 * sin(i * 2.35) if hug and 3 <= i <= 18 else 0,
                    "wind": 0.075 + 0.06 * sin(t),
                },
            )
            for i in range(25)
            for t in [i * pi / 12]
        ],
    )
clip(
    "Magic",
    [
        (1, {}),
        (13, {"spread": 0.1, "cast": 1.42, "lean": 0.11, "blink": 0.1}),
        (23, {"spread": 0.66, "cast": 1.25, "brow": 0.013, "wind": 0.2}),
        (
            36,
            {"spread": 1.31, "cast": 0.33, "nod": -0.118, "brow": 0.009, "wind": 0.78},
        ),
        (51, {"spread": 1.21, "wind": 0.49, "turn": 0.14}),
        (71, {}),
    ],
)
rig.animation_data.action = bpy.data.actions["Wave"]
scene.frame_end = 63
scene.frame_set(1)
bow.hide_render = True
bow.hide_set(True)
day.hide_render = True
day.hide_set(True)


def point_at(obj, target):
    obj.rotation_euler = (
        (Vector(target) - obj.location).to_track_quat("-Z", "Y").to_euler()
    )


cam = link(bpy.data.objects.new("Porträt", bpy.data.cameras.new("Porträt")))
cam.location = (0.59, -3.04, 1.03)
point_at(cam, (0, 0, 0.765))
cam.data.lens = 62
scene.camera = cam
for n, loc, power, col, diam in [
    ("Warm", (-1.6, -2.4, 2.4), 160, (1, 0.81, 0.65), 1.6),
    ("Sky", (1.4, -1.7, 1.18), 99, (0.66, 0.8, 1), 1.3),
    ("Halo", (-0.46, 0.71, 2.05), 25, (1, 0.76, 0.44), 0.6),
]:
    light = bpy.data.lights.new(n, "AREA")
    light.energy, light.color, light.size = power, col, diam
    ob = link(bpy.data.objects.new(n, light))
    ob.location = loc
    point_at(ob, (0, 0, 0.85))
scene.world = bpy.data.worlds.new("Dusk")
scene.world.color = (0.063, 0.044, 0.126)
scene.render.engine = "CYCLES"
scene.cycles.samples = 10
scene.cycles.use_denoising = True
scene.render.resolution_x, scene.render.resolution_y = 900, 1000
scene.render.resolution_percentage = 100
scene.render.filepath = "//../../target/portrait.png"
for area in bpy.context.screen.areas:
    if area.type == "VIEW_3D":
        area.spaces.active.region_3d.view_perspective = "CAMERA"
        area.spaces.active.shading.color_type = "MATERIAL"
        area.spaces.active.overlay.show_overlays = False
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "Leonie.blend"))
export()
