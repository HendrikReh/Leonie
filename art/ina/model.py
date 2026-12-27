"""Blender 5.3: construct Ina, the plush hedgehog in metres (front = -Y)."""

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


cream = paint("Vanille", "ffe5b6")
rose = paint("Wangen", "f49f90")
choc = paint("Samt", "693834")
ink = paint("Glasperlen", "1d1421", 0.21)
glint = paint("Licht", "fffdf4")
orange = paint("Mandarine", "e68943")
lime = paint("Moos", "749334")
yellow = paint("Sonne", "ffcf48")
fur = [
    paint("Flor " + str(i), c)
    for i, c in enumerate(["917363", "998072", "aa9487", "957c70", "b19a89"])
]
yarn = paint("Wolle", "675449")
thread = paint("Köper", "eee0cf")
seam = paint("Naht", "dfb88a")
toy = Model()


# A ring follows the right-hand rule around the sweep direction.
def sweep(rows, mat, striped=False):
    n = len(rows[0])
    faces = []
    for j in range(len(rows) - 1):
        for i in range(n):
            l, r = j * n + i, j * n + (i + 1) % n
            faces.append((l, r, r + n, l + n))
    faces.extend(
        [tuple(reversed(range(n))), tuple(range((len(rows) - 1) * n, len(rows) * n))]
    )
    toy.add([p for row in rows for p in row], faces, mat)
    if striped:
        for i in range(len(faces) - 2):
            if i % n % 3 == 0:
                toy.colors[i - len(faces)] = thread


def ring(z, a, b, y=0, shift=0, n=52):
    return [
        (a * cos(t), y + b * sin(t), z)
        for t in (2 * pi * i / n + shift for i in range(n))
    ]


def tube(start, end, r, mat):
    a, b = Vector(start), Vector(end)
    d = (b - a).normalized()
    u = d.orthogonal().normalized()
    v = d.cross(u)
    rows = []
    for p, s in [
        (a - d * r * 0.98, 0.2),
        (a - d * r * 0.78, 0.63),
        (a - d * r * 0.4, 0.92),
        (a, 1),
        (b, 1),
        (b + d * r * 0.4, 0.92),
        (b + d * r * 0.78, 0.63),
        (b + d * r * 0.98, 0.2),
    ]:
        rows.append(
            [
                p + r * s * (cos(t) * u + sin(t) * v)
                for t in (pi * i / 8 for i in range(16))
            ]
        )
    sweep(rows, mat)


# Flat cushion with short, irregular tufts. The pile is geometry in the GLB too.
def cushion(part, levels):
    toy.part = part
    sweep([ring(*row) for row in levels], fur[0])
    for (z, a, b), (zz, aa, bb) in itertools.pairwise(levels):
        area = math.hypot(zz - z, aa - a, bb - b) * (a + b + aa + bb) * pi / 2
        for _ in range(round(area * 20400)):
            w = rng.random()
            t = rng.uniform(-pi, pi)
            p = Vector(
                (
                    (a + w * (aa - a)) * cos(t),
                    (b + w * (bb - b)) * sin(t),
                    z + w * (zz - z),
                )
            )
            tangent = Vector((-a * sin(t), b * cos(t), 0)).normalized()
            along = Vector(((aa - a) * cos(t), (bb - b) * sin(t), zz - z))
            normal = tangent.cross(along).normalized()
            up = normal.cross(tangent)
            # Soft bent tufts, darker where the threads enter the fabric.
            # Exclude the fabric face and belly, which have their own weave.
            if p.y < 0 and (
                (p.x / 0.118) ** 2 + ((p.z - 0.513) / 0.109) ** 2 < 1
                or (p.x / 0.113) ** 2 + ((p.z - 0.793) / 0.114) ** 2 < 1
            ):
                continue
            field = sin(p.x * 66 + 4 * cos(p.z * 29)) * 0.004
            outward = rng.uniform(0.009, 0.021)
            fall = up * rng.uniform(-0.021, -0.006) + tangent * (
                field + rng.uniform(-0.005, 0.005)
            )
            base = p - normal * 0.002
            mid = p + normal * outward * 0.78 + fall * 0.33
            end = p + normal * outward + fall
            across = tangent * rng.uniform(0.0028, 0.005)
            along = up * 0.003
            toy.add(
                [
                    base - across,
                    base - along,
                    base + across,
                    base + along,
                    mid - across * 0.62,
                    mid - along * 0.65,
                    mid + across * 0.62,
                    mid + along * 0.65,
                    end,
                ],
                [(i, (i + 1) % 4, (i + 1) % 4 + 4, i + 4) for i in range(4)]
                + [(4 + i, 4 + (i + 1) % 4, 8) for i in range(4)],
                rng.choice(fur),
            )


cushion(
    "Body",
    [
        (0.284, 0.04, 0.045),
        (0.288, 0.16, 0.085),
        (0.301, 0.19, 0.102),
        (0.335, 0.207, 0.110),
        (0.405, 0.211, 0.116),
        (0.55, 0.199, 0.110),
        (0.63, 0.186, 0.101),
        (0.661, 0.16, 0.09),
    ],
)
cushion(
    "Head",
    [
        (0.625, 0.154, 0.086),
        (0.657, 0.17, 0.105),
        (0.76, 0.165, 0.117),
        (0.84, 0.152, 0.108),
        (0.907, 0.126, 0.094),
        (0.95, 0.093, 0.076),
        (0.977, 0.054, 0.047),
        (0.99, 0.009, 0.009),
    ],
)
toy.part = "Body"
toy.oval((0, -0.077, 0.527), (0.157, 0.060, 0.149), cream, n=48, rings=32)
toy.part = "Head"
toy.oval((0, -0.082, 0.793), (0.154, 0.082, 0.159), cream, n=52, rings=36)
# Soft taper from cheeks towards the button nose
sweep(
    [
        [(a * cos(t), y, z + b * sin(t)) for t in (i * pi / 22 for i in range(44))]
        for y, z, a, b in [
            (-0.115, 0.75, 0.130, 0.091),
            (-0.143, 0.751, 0.11, 0.08),
            (-0.177, 0.752, 0.078, 0.061),
            (-0.196, 0.755, 0.048, 0.041),
            (-0.211, 0.761, 0.027, 0.024),
        ]
    ],
    cream,
)
toy.oval((0, -0.217, 0.763), (0.035, 0.026, 0.031), choc, n=32, rings=18)
for i in range(8):
    z = 0.871 + i * 0.009
    y = -0.082 - 0.082 * math.sqrt(1 - ((z - 0.793) / 0.166) ** 2)
    tube((0, y, z), (0, y + 0.002, z + 0.005), 0.0011, seam)
# Stitched smile stays just below the articulated mouth.
for i in range(-9, 9):

    def stitch(j):
        t = j / 9
        return (0.048 * t, -0.188 + 0.005 * t * t, 0.698 + 0.019 * t * t)

    tube(stitch(i), stitch(i + 1), 0.0026, choc)
toy.part = "Mouth"
toy.oval((0, -0.182, 0.699), (0.017, 0.009, 0.011), choc)
for s, side in [(-1, "L"), (1, "R")]:
    toy.part = "Head"
    toy.oval((s * 0.099, -0.145, 0.761), (0.018, 0.009, 0.023), rose, s * 0.18)
    toy.oval((s * 0.127, -0.044, 0.913), (0.029, 0.026, 0.032), cream, -s * 0.55)
    toy.oval((s * 0.129, -0.061, 0.917), (0.021, 0.014, 0.021), yarn, -s * 0.55)
    for i in range(-2, 3):
        x = s * 0.129 + i * 0.006
        tube((x - 0.005, -0.075, 0.909), (x + 0.005, -0.075, 0.925), 0.001, thread)
    toy.part = "Eye." + side
    toy.oval((s * 0.081, -0.151, 0.818), (0.011, 0.010, 0.017), ink, s * 0.10)
    toy.oval((s * 0.081 - 0.002, -0.159, 0.823), (0.0035, 0.0025, 0.0045), glint)
    arm, hand, leg, foot = (
        (yellow, orange, lime, orange) if s < 0 else (orange, lime, yellow, lime)
    )
    toy.part = "Arm." + side
    tube((s * 0.171, 0, 0.565), (s * 0.275, -0.004, 0.49), 0.021, arm)
    toy.part = "Fore." + side
    tube((s * 0.275, -0.004, 0.49), (s * 0.335, -0.013, 0.425), 0.020, arm)
    tube((s * 0.335, -0.013, 0.425), (s * 0.354, -0.016, 0.402), 0.022, hand)
    toy.part = "Leg." + side
    tube((s * 0.135, 0, 0.31), (s * 0.14, -0.003, 0.17), 0.025, leg)
    toy.part = "Shin." + side
    tube((s * 0.14, -0.003, 0.17), (s * 0.137, -0.012, 0.06), 0.024, leg)
    tube((s * 0.137, -0.012, 0.058), (s * 0.138, -0.017, 0.026), 0.0255, foot)

toy.part = "Body"
sweep(
    [
        ring(z, a, b, -0.023, (z - 0.64) * 4, 360)
        for z, a, b in [
            (0.606, 0.177, 0.123),
            (0.61, 0.19, 0.13),
            (0.621, 0.195, 0.133),
            (0.654, 0.193, 0.133),
            (0.668, 0.188, 0.128),
            (0.672, 0.176, 0.124),
        ]
    ],
    yarn,
    True,
)
toy.oval((-0.13, -0.155, 0.643), (0.037, 0.032, 0.033), yarn, 0.3)
toy.part = "Scarf"
for x, z, length, tilt in [(-0.15, 0.643, 0.146, -0.53), (-0.121, 0.642, 0.181, 0.19)]:
    rows = []
    for i in range(17):
        h = length * i / 16
        rows.append(
            [
                (
                    x + tilt * h + 0.025 * cos(t),
                    -0.151 - 0.031 * sin(i * pi / 27) - 0.008 * sin(t),
                    z - h + 0.004 * cos(t),
                )
                for t in (2 * pi * j / 42 + i * 0.18 for j in range(42))
            ]
        )
    sweep(rows, yarn, True)
    for j in range(-4, 5):
        x0 = x + tilt * length + 0.004 * j
        tube(
            (x0, -0.181, z - length + 0.002),
            (x0 + 0.003, -0.18, z - length - 0.007),
            0.0016,
            thread,
        )

body = toy.mesh("Ina • Kuscheligel", "ina.body")
rig = link(bpy.data.objects.new("Ina", bpy.data.armatures.new("Inas Skelett")))
rig["game_id"] = "ina.rig"
rig.select_set(True)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")


def joint(name, point, parent="Body"):
    bone = rig.data.edit_bones.new(name)
    bone.head = point
    bone.tail = Vector(point) + Vector((0, 0, 0.06))
    if parent:
        bone.parent = rig.data.edit_bones[parent]


joint("Body", (0, 0, 0.31), None)
joint("Head", (0, 0, 0.65))
joint("Mouth", (0, -0.182, 0.699), "Head")
joint("Scarf", (-0.13, -0.14, 0.64))
joint("Hug", (0, -0.146, 0.515))
for s, side in [(-1, ".L"), (1, ".R")]:
    joint("Eye" + side, (s * 0.081, -0.151, 0.818), "Head")
    joint("Arm" + side, (s * 0.171, 0, 0.565))
    joint("Fore" + side, (s * 0.275, -0.004, 0.49), "Arm" + side)
    joint("Leg" + side, (s * 0.135, 0, 0.31))
    joint("Shin" + side, (s * 0.14, -0.003, 0.17), "Leg" + side)
    joint("Carry" + side, (s * 0.168, -0.06, 0.454))
bpy.ops.object.mode_set(mode="OBJECT")
body.modifiers.new("Rig", "ARMATURE").object = rig
body.parent = rig
rig.animation_data_create()


# Y is up, Z points out of the face in each bone's local space.
def pose(
    lift=0,
    tilt=0,
    nod=0,
    turn=0,
    lean=0,
    eyes=1,
    mouth=0,
    bow=0,
    arms=0,
    reach=0,
    legs=0,
    step=0,
    bend=0,
    swing=0,
    tail=0,
    stride=0,
):
    for b in rig.pose.bones:
        b.rotation_mode = "XYZ"
        b.rotation_euler = (0, 0, 0)
        b.scale = (1, 1, 1)
        b.location = (0, 0, 0)
        sign = 1 if b.name.endswith(".R") else -1
        part = b.name.split(".")[0]
        if part == "Body":
            b.location.y = lift
            b.rotation_euler = (bow, 0, lean)
        elif part == "Head":
            b.rotation_euler = (nod, turn, tilt)
        elif part == "Eye":
            b.scale.y = eyes
        elif part == "Mouth":
            b.scale = (1, max(0.001, mouth), 1)
            b.location.z = 0 if mouth else -0.05
        elif part == "Arm":
            b.rotation_euler = (
                -reach * 0.43 + step * sign * 0.85,
                -sign * reach * 0.875,
                arms * sign * 1.18,
            )
        elif part == "Fore":
            b.rotation_euler = (-0.31 * reach, -0.33 * sign * reach, sign * 0.15 * arms)
        elif part == "Scarf":
            b.rotation_euler = (-0.07 - swing, 0, tail)
        elif part == "Leg":
            b.rotation_euler = (-legs - sign * step, 0, sign * stride)
        elif part == "Shin":
            b.rotation_euler = (bend - sign * step * 0.18, 0, sign * stride * 0.4)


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


clip("Plush", [(1, {}), (61, {})])
clip(
    "Carry",
    [
        (
            1 + 5 * i,
            {
                "lift": 0.15 + 0.024 * cos(2 * t),
                "tilt": -0.09 * sin(t),
                "lean": 0.075 * sin(t),
                "nod": 0.06,
                "arms": -0.43 + 0.06 * sin(t),
                "step": 0.24 * cos(t),
                "legs": 0.14,
                "bend": 0.24 + 0.17 * sin(2 * t),
                "swing": 0.2 + 0.11 * sin(2 * t),
                "tail": 0.18 * cos(t),
            },
        )
        for i in range(13)
        for t in [i * pi / 6]
    ],
)
clip(
    "Wake",
    [
        (1, {}),
        (12, {"tilt": 0.045}),
        (20, {"nod": -0.12, "eyes": 0.17, "arms": 0.11}),
        (25, {"nod": -0.16, "eyes": 0.1, "arms": 0.18, "mouth": 0.55}),
        (
            30,
            {
                "lift": 0.11,
                "nod": 0.13,
                "arms": 0.68,
                "legs": 0.39,
                "eyes": 0.09,
                "swing": 0.42,
                "mouth": 1,
                "stride": 0.19,
            },
        ),
        (
            36,
            {
                "lift": 0.045,
                "nod": 0.08,
                "arms": 0.24,
                "legs": 0.46,
                "eyes": 0.12,
                "swing": 0.58,
                "mouth": 0.28,
            },
        ),
        (43, {"arms": -0.21, "eyes": 0.25, "swing": 0.24}),
        (51, {"tilt": 0.13, "turn": -0.13, "eyes": 1.13}),
        (59, {"tilt": 0.14, "turn": -0.12, "mouth": 0.5}),
        (65, {"tilt": 0.1, "mouth": 0.94, "nod": -0.05}),
        (72, {"tilt": 0.07, "mouth": 0.22}),
        (78, {"tilt": 0.09, "mouth": 0.54}),
        (84, {"tilt": 0.12}),
        (100, {"tilt": 0.11, "turn": 0.05}),
    ],
)
clip(
    "Talk",
    [
        (
            1 + i * 3,
            {
                "tilt": 0.10 * cos(i * 0.21),
                "nod": 0.038 * sin(i * 0.88),
                "turn": 0.08 * sin(i * 0.3),
                "eyes": 0.1 if i == 14 else 1,
                "arms": 0.11 * sin(i * 0.63),
                "reach": 0.14,
                "swing": 0.06,
                "tail": 0.06 * sin(i * 0.35),
                "mouth": v,
            },
        )
        for i, v in enumerate(
            [
                0,
                0,
                0.32,
                0.88,
                0.25,
                0.5,
                0.75,
                0.22,
                0.62,
                0.34,
                0.1,
                0.75,
                0.45,
                0.22,
                0.49,
                0.35,
                0.8,
                0.42,
                0.18,
                0,
                0,
            ]
        )
    ],
)
clip(
    "Run",
    [
        (
            1 + 2 * i,
            {
                "lift": 0.008 + 0.064 * sin(t) ** 2,
                "lean": 0.049 * cos(t),
                "nod": 0.05 * cos(2 * t),
                "bow": 0.095,
                "arms": -0.14,
                "reach": 0.23,
                "step": 0.79 * sin(t),
                "bend": 0.38 - 0.23 * cos(2 * t),
                "swing": 0.13 + 0.115 * sin(2 * t),
                "tail": 0.21 * cos(t),
                "stride": 0.075,
            },
        )
        for i in range(13)
        for t in [i * pi / 6]
    ],
)
clip(
    "Hug",
    [
        (1, {}),
        (10, {"arms": 0.56, "reach": 0.36, "tilt": 0.075}),
        (17, {"lift": 0.054, "arms": 0.55, "reach": 0.79, "legs": 0.27, "swing": 0.14}),
        (
            24,
            {
                "lift": 0.11,
                "arms": 0.39,
                "reach": 1.48,
                "legs": 0.37,
                "eyes": 0.12,
                "tilt": -0.08,
                "tail": 0.18,
                "swing": 0.25,
            },
        ),
        *[
            (
                28 + i * 4,
                {
                    "lift": 0.113 + 0.012 * sin(i * 0.66),
                    "tilt": -0.102,
                    "nod": 0.04,
                    "lean": 0.058 * sin(i * 0.51),
                    "arms": 0.38,
                    "reach": 1.59,
                    "legs": 0.26 + 0.12 * cos(i * 0.75),
                    "bend": 0.36,
                    "eyes": 0.10,
                    "tail": 0.10 * cos(i * 0.5),
                    "swing": 0.16,
                    "mouth": v,
                },
            )
            for i, v in enumerate(
                [0, 0.66, 0.29, 0.55, 0.72, 0.24, 0.93, 0.23, 0.55, 0.32, 0, 0, 0]
            )
        ],
        (
            84,
            {
                "lift": 0.055,
                "tilt": -0.04,
                "arms": 0.27,
                "reach": 0.56,
                "eyes": 0.45,
                "legs": 0.31,
            },
        ),
        (95, {}),
    ],
)
clip(
    "Sleep",
    [
        (1, {}),
        (12, {"nod": 0.07, "lift": -0.04, "legs": 0.58, "arms": -0.31, "eyes": 0.53}),
        (
            25,
            {
                "lift": -0.218,
                "legs": 1.43,
                "bend": 0.07,
                "nod": 0.08,
                "arms": -0.48,
                "reach": 0.45,
                "eyes": 0.1,
                "tail": 0.2,
                "swing": 0.25,
            },
        ),
        *[
            (
                34 + i * 14,
                {
                    "lift": -0.265,
                    "legs": 1.52,
                    "nod": 0.096 + 0.022 * cos(i * pi),
                    "tilt": 0.117,
                    "arms": -0.53,
                    "reach": 0.61,
                    "eyes": 0.095,
                    "swing": 0.13 + 0.023 * cos(i * pi),
                    "tail": 0.08,
                    "bend": 0.045 + 0.025 * sin(i),
                },
            )
            for i in range(7)
        ],
    ],
)
rig.animation_data.action = bpy.data.actions["Wake"]
scene.frame_end = 100
scene.frame_set(1)


def point_at(obj, target):
    obj.rotation_euler = (
        (Vector(target) - obj.location).to_track_quat("-Z", "Y").to_euler()
    )


cam = link(bpy.data.objects.new("Porträt", bpy.data.cameras.new("Porträt")))
cam.location = (0.59, -2.05, 0.72)
point_at(cam, (0, 0, 0.51))
cam.data.lens = 62
scene.camera = cam
for n, loc, power, col, diam in [
    ("Warm", (-1.6, -2.4, 2.4), 128, (1, 0.81, 0.65), 1.6),
    ("Sky", (1.4, -1.7, 1.18), 82, (0.66, 0.8, 1), 1.3),
    ("Halo", (-0.46, 0.136, 1.57), 13, (1, 0.76, 0.44), 0.6),
]:
    light = bpy.data.lights.new(n, "AREA")
    light.energy, light.color, light.size = power, col, diam
    ob = link(bpy.data.objects.new(n, light))
    ob.location = loc
    point_at(ob, (0, 0, 0.46))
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
bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "Ina.blend"))
export()
