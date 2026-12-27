"""Blender 5.3 garden scenery, in metres relative to garden::X.
Coordinates are Bevy's (right, up, toward the gate), mapped at mesh creation.
All branching, leaf placement and colour variation are baked at export time.
"""

from math import sin, cos, pi, tau, exp, sqrt
from pathlib import Path
import random
import bpy
from mathutils import Vector as V

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / "assets/garten"
OUT.mkdir(exist_ok=True, parents=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
rng = random.Random(4792)
rand = rng.uniform
pick = rng.choice
up = V((0, 1, 0))


def horizontal(a):
    return V((cos(a), 0, sin(a)))


def color(c):
    return V([((v / 255 + 0.055) / 1.055) ** 2.4 for v in bytes.fromhex(c)])


verts, faces, tones = [], [], []


def point(p, tint):
    x, y, z = p
    verts.append((x, -z, y))
    tones.append((*tint, 1.0))
    return len(verts) - 1


def quad(a, b, c, d):
    faces.append((a, b, c, d))


def finish(name):
    data = bpy.data.meshes.new(name)
    data.from_pydata(verts, [], faces)
    data.update()
    assert not data.validate(verbose=True), name
    data.polygons.foreach_set("use_smooth", [True] * len(faces))
    layer = data.color_attributes.new(name="Tint", type="FLOAT_COLOR", domain="POINT")
    layer.data.foreach_set("color", [v for col in tones for v in col])
    data.color_attributes.active_color = layer
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.use_backface_culling = False
    tree = mat.node_tree
    col = tree.nodes.new("ShaderNodeVertexColor")
    col.layer_name = "Tint"
    shader = tree.nodes.get("Principled BSDF")
    shader.inputs["Roughness"].default_value = 0.92
    tree.links.new(col.outputs[0], shader.inputs["Base Color"])
    data.materials.append(mat)
    obj = bpy.data.objects.new(name, data)
    obj["game_id"] = "garten." + name
    bpy.context.collection.objects.link(obj)
    print(name, len(verts), len(faces))
    verts.clear()
    faces.clear()
    tones.clear()


# Turn a sequence of profile rings into one continuous surface.
def connect(rows, cap=True):
    n = len(rows[0])
    for a, b in zip(rows, rows[1:]):
        for i in range(n):
            j = (i + 1) % n
            quad(a[i], a[j], b[j], b[i])
    if cap:
        faces.extend((tuple(reversed(rows[0])), tuple(rows[-1])))


def stem(path, radii, c, n=8, bark=False):
    path = list(map(V, path))
    axis = None
    rows = []
    for i, (p, r) in enumerate(zip(path, radii, strict=True)):
        tangent = (path[min(len(path) - 1, i + 1)] - path[max(0, i - 1)]).normalized()
        if axis is None:
            axis = tangent.orthogonal()
        axis = (axis - tangent * axis.dot(tangent)).normalized()
        other = tangent.cross(axis)
        ring = []
        for j in range(n):
            a = tau * j / n
            grain = (
                0.5 * sin(7 * a + 0.4 * i)
                + 0.35 * sin(11 * a - 0.3 * i)
                + 0.15 * cos(3 * a)
            )
            radius = r * (1 + 0.11 * grain if bark else 1)
            shade = (0.84 + 0.27 * grain if bark else 1) * (0.68 + 0.46 * i / len(path))
            ring.append(point(p + radius * (axis * cos(a) + other * sin(a)), c * shade))
        rows.append(ring)
    connect(rows)


def cushion(p, scale, c, n=10, m=6, rough=0):
    rows = []
    phase = rand(0, tau)
    for j in range(m + 1):
        a = (j / m - 0.5) * 3.11
        ring = []
        for i in range(n):
            t = -tau * i / n
            k = 1 + rough * (
                0.6 * cos(5 * t + phase + 2 * a) + 0.4 * sin(3 * t - 6 * a)
            )
            off = V(
                (
                    cos(t) * cos(a) * scale[0],
                    sin(a) * scale[1],
                    sin(t) * cos(a) * scale[2],
                )
            )
            ring.append(point(V(p) + off * k, c * (0.83 + 0.41 * sin(a)) * k))
        rows.append(ring)
    connect(rows)


# A folded leaf tapers to a point, with a darker base and a raised midrib.
def leaf(base, direction, width, c):
    direction = V(direction)
    base = V(base)
    across = direction.cross(up).normalized() * width
    a = point(base, c * 0.52)
    r = point(base + direction * 0.48 + across, c * 0.90)
    b = point(base + direction, c * 1.14)
    l = point(base + direction * 0.48 - across, c * 0.75)
    mid = point(base + direction * 0.5 + up * width * 0.44, c * 1.09)
    faces.extend([(a, r, mid), (r, b, mid), (b, l, mid), (l, a, mid)])


def flower(p, r, c):
    p = V(p)
    for i in range(5):
        d = horizontal(i * tau / 5 + 0.33)
        leaf(p, d * r + up * r * rand(0.12, 0.52), r * 0.40, c)
    cushion(p + up * r * 0.18, (r * 0.28, r * 0.24, r * 0.28), color("ffcf60"), 5, 3)


# A continuous sky gradient and three receding, irregular hill silhouettes.
for i in range(120):
    a = tau * i / 120
    b = tau * (i + 1) / 120

    def band(angle):
        return [
            point(horizontal(angle) * 23 + up * y, color(c))
            for y, c in [
                (-4, "ffe9c3"),
                (2, "ffe4c5"),
                (6, "ffdfd9"),
                (12, "a1d5f8"),
                (26, "5886ce"),
            ]
        ]

    aa, bb = band(a), band(b)
    for j in range(len(aa) - 1):
        quad(aa[j], bb[j], bb[j + 1], aa[j + 1])
for layer, (radius, high, bottom, top) in enumerate(
    [
        (21, 5.7, "efd1d5", "adacca"),
        (19.8, 4.2, "c0c6c2", "829fae"),
        (18, 2.4, "87afa3", "547b91"),
    ]
):
    cols = []
    for i in range(361):
        a = i * tau / 360
        h = (
            high
            + 0.55 * sin(6 * a + layer)
            + 0.55 * cos(11 * a + layer * 2)
            + 0.18 * sin(22 * a)
            + 0.18 * cos(15 * a)
        )
        cols.append(
            [
                point(horizontal(a) * radius + up * y, color(c))
                for y, c in [(-1, bottom), (h, top)]
            ]
        )
    for a, b in zip(cols, cols[1:]):
        quad(a[0], b[0], b[1], a[1])
# Cloud banks and painted layers of distant firs frame the playable meadow.
for i in range(17):
    d = horizontal(i * tau / 17 + 0.16)
    right = d.cross(up)
    origin = d * 21.6 + up * rand(6.6, 10.2)
    for k in range(-4, 5):
        h = rand(0.3, 0.88) * (1 - 0.14 * abs(k))
        cushion(
            origin + right * k * 0.53, (1.13, h, 0.76), color("fff6df"), 10, 5, 0.06
        )
for i in range(136):
    a = tau * i / 136
    origin = horizontal(a) * rand(15.7, 17.1)
    right = horizontal(a).cross(up)
    h = rand(2, 4.2)
    c = color(pick(["547f81", "6c9693", "658392", "66958d"]))
    for j in range(4):
        width = (1 - j * 0.16) * h * 0.24
        root = origin + up * h * (0.13 * j + 0.16)
        faces.append(
            (
                point(root - right * width, c * 0.86),
                point(root + right * width, c * 0.86),
                point(root + up * h * 0.45, c * 1.1),
            )
        )
finish("Abendhimmel")


# Ground colour travels from warm clearings into mossy shade.
def meadow(x, z):
    t = (
        0.46
        + 0.16 * sin(1.5 * x + 0.8 * sin(z * 2))
        + 0.12 * cos(3 * z + x)
        + 0.13 * sin(x * 3 - z * 2)
    )
    t += 0.18 * exp(-0.13 * (x * x + z * z))
    shade = 0.96 - 0.29 * exp(-0.55 * (x * x + (z + 4.3) ** 2))
    return color("428968").lerp(color("b7d764"), t) * shade


rows = []
for j in range(126):
    row = []
    for i in range(151):
        x, z = (i - 75) * 0.26, (j - 60) * 0.28
        row.append(point((x, -0.004, z), meadow(x, z) * rand(0.93, 1.07)))
    rows.append(row)
for a, b in zip(rows, rows[1:]):
    for i in range(len(a) - 1):
        quad(a[i], b[i], b[i + 1], a[i + 1])
finish("Moos")
# Uneven worn flagstones in the existing path.
for i in range(8):
    p = V((0.15 * cos(i * 2), 0, 4.76 - 0.94 * i))
    angles = [(-tau * j / 12, rand(0.87, 1.12)) for j in range(12)]
    rows = []
    rock = color(pick(["edc49f", "f9d6ad", "e9ba8d", "ffcda8"]))
    for h, size, tint in [
        (-0.03, 0.96, 0.58),
        (0.014, 1, 0.75),
        (0.035, 0.91, 1),
        (0.039, 0.58, 1.08),
    ]:
        rows.append(
            [
                point(
                    p + V((0.7 * cos(a) * r * size, h, 0.38 * sin(a) * r * size)),
                    rock * tint,
                )
                for a, r in angles
            ]
        )
    connect(rows)
    for j in range(4):
        x = pick([-1, 1]) * rand(0.68, 1.1)
        cushion(p + V((x, 0, rand(-0.4, 0.4))), (0.087, 0.043, 0.076), rock, 7, 3, 0.1)
finish("Gartenpfad")


# Avoid all interactive spots, including the pond and the three jump pads.
def clear(x, z):
    return (
        abs(x) < 0.93
        or (abs(x) < 2.36 and z > 5)
        or any(
            (x - a) ** 2 + (z - b) ** 2 < r * r
            for a, b, r in [
                (6.6, 0.9, 2),
                (-6.5, 0.25, 1.37),
                (5.1, 5, 1.7),
                (-7.3, -4.9, 1.5),
                (-3.1, -1.7, 1.1),
                (3.1, -1.7, 1.1),
            ]
        )
    )


for _ in range(3800):
    x, z = rand(-10, 10), rand(-6, 8.5)
    if clear(x, z):
        continue
    base = V((x, -0.008, z))
    height = rand(0.04, 0.175) * (1.55 if abs(x) > 7 or z < -4 else 1)
    c = meadow(x, z) * rand(0.76, 1.48)
    for i in range(4):
        a = rand(0, tau)
        leaf(
            base,
            horizontal(a) * height * rand(0.36, 1.18) + up * height * rand(0.62, 1.21),
            height * 0.17,
            c,
        )
    if height > 0.11 and rng.random() < 0.14:
        flower(
            base + up * height * 0.8,
            rand(0.048, 0.107),
            color(pick(["fff3cf", "ff96b4", "fee278", "c7a6fa"])),
        )
# Drift planting, with a different height for each blossom.
for side in [-1, 1]:
    for x, z in [
        (1.85, 4.35),
        (3.1, 3.8),
        (2.6, 0.18),
        (4.9, -3.9),
        (1.72, -3.38),
        (7.7, 3.29),
        (6.1, -2.62),
        (3.27, 6.53),
    ]:
        for j in range(18):
            a = rand(0, tau)
            base = V((side * x + rand(-0.72, 0.72), 0, z + rand(-0.36, 0.36)))
            if clear(base.x, base.z):
                continue
            end = base + up * rand(0.12, 0.41) + horizontal(a) * 0.11
            stem(
                [base, base.lerp(end, 0.48) - horizontal(a) * 0.04, end],
                [0.012, 0.011, 0.007],
                color("4e9552"),
                4,
            )
            leaf(base, horizontal(a) * 0.16 + up * 0.18, 0.069, color("599947"))
            leaf(base, -horizontal(a) * 0.12 + up * 0.12, 0.07, color("80b743"))
            flower(
                end,
                rand(0.085, 0.163),
                color(pick(["ff8db6", "ffc293", "fff1b7", "ce96ff", "ffbeca"])),
            )
finish("Wiesenblumen")

# Blended banks of fern leaves along all four edges.
for side in [-1, 1]:
    for j in range(23):
        x, z = side * (9.98 + 0.24 * cos(j)), j * 0.69 - 6.4
        for a, b in [(x, z), ((j - 11) * 0.94, side * 7.82 + 1.0)]:
            if abs(a) < 2.35 and b > 0:
                continue
            center = V((a, rand(0.06, 0.32), b))
            c = color(pick(["25765b", "328764", "498e67", "437a68"]))
            cushion(center, (1.05, rand(0.63, 0.98), 0.88), c, 12, 7, 0.21)
            for _ in range(60):
                angle = rand(0, tau)
                d = horizontal(angle)
                p = center + d * rand(0.54, 0.91) + up * rand(0, 0.64)
                leaf(p, d * 0.33 + up * rand(0.13, 0.5), 0.115, c * rand(1.05, 1.88))
finish("Farn")

# Crooked trunk and diverging roots. A clear face at the centre frames the portal.
wood = color("a05b47")
tree = V((0, 0, -4.3))


def branch(points, radii, n=16):
    stem([tree + V(p) for p in points], radii, wood, n, True)


branch(
    [
        (0, -0.15, 0),
        (0.04, 0.23, 0),
        (-0.08, 0.77, -0.03),
        (-0.17, 1.63, -0.04),
        (-0.04, 2.18, -0.08),
        (0.3, 2.91, 0),
        (0.19, 3.8, -0.25),
        (0.6, 4.96, -0.3),
    ],
    [1.01, 0.92, 0.79, 0.69, 0.75, 0.49, 0.32, 0.11],
    36,
)
for i in range(9):
    d = horizontal(i * tau / 9)
    branch(
        [
            (0, 0.64, 0),
            d * 0.69 + up * 0.35,
            d * 1.13 + up * 0.14,
            d * rand(1.5, 2.25) - up * 0.04,
        ],
        [0.36, 0.34, 0.19, 0.018],
    )
for s in [-1, 1]:
    branch(
        [
            (0, 1.48, 0),
            (0.73 * s, 2.08, 0.01),
            (1.39 * s, 2.27, 0.05),
            (2.12 * s, 2.88, -0.03),
            (2.94 * s, 3.14, 0.06),
            (3.46 * s, 3.77, 0.18),
        ],
        [0.48, 0.41, 0.29, 0.21, 0.128, 0.03],
        22,
    )
    branch(
        [
            (s * 0.73, 2.08, 0),
            (s * 1.28, 2.86, 0.29),
            (s * 1.19, 3.43, 0.5),
            (s * 1.71, 4.48, 0.34),
        ],
        [0.23, 0.19, 0.116, 0.018],
    )
    branch(
        [
            (0, 2.18, 0),
            (0.22 * s, 3.03, -0.05),
            (1.01 * s, 3.99, 0.1),
            (1.36 * s, 4.84, 0),
        ],
        [0.31, 0.24, 0.14, 0.03],
    )
    for x, y, z in [(1.26, 2.3, 0.07), (2.11, 2.82, -0.06), (2.63, 3.11, 0.03)]:
        branch(
            [
                (x * s, y, z),
                ((x + 0.1) * s, y + 0.44, z + 0.25),
                ((x + 0.55) * s, y + 0.76, z + 0.39),
            ],
            [0.097, 0.071, 0.015],
        )
# Higher branches with small hanging twigs support the apple positions in Bevy.
for x, y, z in [
    (-2.51, 3.1, 0.88),
    (-1.64, 3.54, 1.48),
    (-0.88, 2.88, 1.27),
    (0.14, 3.52, 1.44),
    (0.81, 2.93, 1.19),
    (1.49, 3.97, 1.47),
    (2.28, 3.16, 1.0),
    (2.85, 3.78, 0.93),
    (-0.67, 4.32, 1.41),
]:
    branch(
        [
            (x * 0.8, y + 0.26, 0),
            (x - 0.08, y + 0.44, z * 0.65),
            (x + 0.025, y + 0.36, z),
            (x, y + 0.12, z),
        ],
        [0.086, 0.053, 0.025, 0.014],
        8,
    )
finish("Apfelholz")
greens = [
    color(c) for c in ["2e7956", "438f4b", "629d44", "739b41", "559757", "4a9461"]
]
for cx, cy, cz, rx, ry, rz in [
    (-3.04, 3.61, 0, 1.12, 0.64, 0.98),
    (-2.05, 4.12, -0.1, 1.33, 0.84, 1.05),
    (-1.23, 3.62, 0.39, 1.16, 0.71, 0.75),
    (-0.82, 4.94, 0.04, 1.53, 0.81, 1.04),
    (0.49, 5.28, -0.24, 1.53, 0.93, 1.1),
    (1.53, 4.27, 0.07, 1.49, 0.94, 1.14),
    (2.86, 3.86, 0.04, 1.23, 0.86, 0.96),
    (0.52, 3.62, 0.34, 1.32, 0.68, 0.67),
    (2.11, 3.29, -0.29, 1.04, 0.55, 0.72),
]:
    p = tree + V((cx, cy, cz))
    c = pick(greens)
    for j in range(6):
        a = j * tau / 6
        cushion(
            p + V((0.4 * rx * cos(a), ry * rand(-0.3, 0.25), 0.38 * rz * sin(a))),
            (rx * 0.64, ry * 0.76, rz * 0.62),
            c * rand(0.74, 1),
            11,
            7,
            0.14,
        )
    for j in range(500):
        h = rand(-1, 1)
        d = horizontal(rand(0, tau)) * sqrt(1 - h * h)
        q = p + V((d.x * rx, h * ry, d.z * rz)) * rand(0.74, 1.05)
        size = rand(0.17, 0.38)
        tint = pick(greens) * (0.98 + 0.46 * h) * rand(0.84, 1.42)
        leaf(
            q,
            (d + horizontal(rand(0, tau)) * 0.64 + up * rand(-0.62, 0.68)) * size,
            size * 0.37,
            tint,
        )
        if j % 35 == 0:
            flower(q + d * 0.13, 0.09, color(pick(["ffbac4", "fff2d6"])))
finish("Blattwerk")
# The top of each cap is the same height as the playable platform.
# The animated, gold success seal and its trail remain in the Bevy scene.
for index, (x, z, tone) in enumerate(
    [(0, 1.2, "ee4e87"), (-3.1, -1.7, "459eea"), (3.1, -1.7, "ff9850")]
):
    center = V((x, 0, z))
    for base, profile in [
        (
            "ffeac7",
            [
                (-0.04, 0.46, 0.74),
                (0.045, 0.44, 0.92),
                (0.12, 0.37, 0.87),
                (0.21, 0.29, 0.72),
                (0.32, 0.33, 0.68),
                (0.37, 0.44, 0.68),
            ],
        ),
        (
            "ffe3c3",
            [
                (0.29, 0.29, 0.52),
                (0.324, 0.63, 0.74),
                (0.386, 0.85, 0.82),
                (0.411, 0.91, 1),
            ],
        ),
        (
            tone,
            [
                (0.374, 0.87, 0.78),
                (0.402, 0.935, 0.82),
                (0.446, 0.96, 0.96),
                (0.491, 0.933, 1),
                (0.545, 0.83, 1.05),
                (0.618, 0.58, 1.05),
                (0.649, 0.35, 1.04),
                (0.663, 0.2, 1.1),
                (0.667, 0.04, 1.1),
            ],
        ),
    ]:
        rows = []
        for h, r, tint in profile:
            ring = []
            for j in range(72):
                a = -tau * j / 72
                wobble = 0.015 * cos(7 * a + index) + 0.012 * sin(4 * a)
                groove = (
                    0.075 * cos(a * 36) if base == "ffe3c3" else 0.019 * cos(18 * a)
                )
                ring.append(
                    point(
                        center
                        + horizontal(a) * r * (1 + wobble)
                        + up * (h + wobble * r * 0.46),
                        color(base) * tint * (1 + groove),
                    )
                )
            rows.append(ring)
        connect(rows)
    for count, r, h, size in [
        (10, 0.72, 0.584, 0.068),
        (8, 0.48, 0.636, 0.046),
        (13, 0.885, 0.52, 0.034),
    ]:
        for i in range(count):
            angle = tau * (i + 0.22) / count
            p = center + horizontal(angle) * r + up * h
            cushion(p, (size, 0.035, size), color("fffadc"), 9, 5, 0.03)
    for j in range(24):
        d = horizontal(j * tau / 24)
        leaf(center + d * 0.36, d * 0.26 + up * rand(0.12, 0.26), 0.086, pick(greens))
    finish("Pilz" + str(index))

# Scalloped shingles, a small round attic light, trim and climbing roses.
house = V((-7.3, 0, -4.9))
for sign in [-1, 1]:
    for row in range(6):
        x = (row + 0.51) * 0.309
        for col in range(10):
            z = -1.32 + col * 0.293 + 0.05 * (row % 2)
            center = house + V((sign * x, 2.77 - 0.48 * x, z))
            c = color(pick(["bb445e", "dc6176", "bf4759", "de5874", "e25c72"]))
            cushion(center, (0.216, 0.115, 0.201), c, 9, 5, 0.028)
    stem(
        [house + V((0, 2.82, 1.50)), house + V((sign * 1.89, 1.918, 1.50))],
        [0.068, 0.068],
        color("ffe7b5"),
        10,
    )
    for j in range(6):
        p = house + V((sign * (1.34 + 0.1 * cos(j)), 0.32 + j * 0.29, 1.29))
        for _ in range(6):
            leaf(
                p,
                V((rand(-0.31, 0.31), rand(0.09, 0.29), rand(0.05, 0.16))),
                0.076,
                pick(greens),
            )
        cushion(
            p + V((0, 0.15, 0.13)),
            (0.095, 0.091, 0.092),
            color(pick(["ffd0be", "ff7f9b", "ee6280"])),
            9,
            6,
            0.22,
        )
    for j in range(4):
        p = house + V((sign * (0.7 + j * 0.19), 0, 1.16))
        stem([p, p + up * 2], [0.016, 0.016], color("89d3c3"), 6)
for i in range(28):
    a = tau * i / 28
    p = house + V((0.28 * cos(a), 2.1 + 0.28 * sin(a), 1.25))
    cushion(p, (0.047, 0.047, 0.044), color("fff0cb"), 7, 4)
cushion(house + V((0, 2.1, 1.21)), (0.263, 0.263, 0.058), color("ffce72"))
for d in [V((0, 0.245, 0)), V((0.245, 0, 0))]:
    center = house + V((0, 2.1, 1.26))
    stem([center - d, center + d], [0.023, 0.023], color("fff2d6"))
finish("Rosenhaus")

bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "Apfelgarten.blend"))
bpy.ops.export_scene.gltf(
    filepath=str(OUT / "Apfelgarten.glb"),
    export_format="GLB",
    export_vertex_color="ACTIVE",
    export_animations=False,
    export_extras=True,
    export_yup=True,
)
