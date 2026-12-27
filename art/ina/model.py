"""Blender 5.3: construct Ina in metres (front = -Y).

kuschel.py sculpts cushion, felt, fur and scarf. This file joins them to the rig,
adds the clips and exports the GLB.
"""

import sys
from math import cos, pi, sin
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "figuren")]

import kuschel
from export import export
from stoff import Figure, felt, herringbone, paint, tufts

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
scene.frame_start, scene.frame_end = 1, 121
scene.unit_settings.system = "METRIC"


def link(obj):
    scene.collection.objects.link(obj)
    return obj


# The game recognises the materials by name and adds pile and sheen.
mats = {
    "filz": paint("Filz", *felt(), roughness=0.95),
    "flor": paint("Flor", *tufts(), roughness=0.9, cutout=0.40),
    "fischgrat": paint("Fischgrat", *herringbone(), roughness=0.95),
    "glatt": paint("Glatt", roughness=0.6),
    "knopf": paint("Knopf", roughness=0.12),
}
toy = Figure()
for part in kuschel.PARTS:
    part(toy, mats)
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
bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "Ina.blend"), compress=True)
export()
