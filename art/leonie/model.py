"""Blender 5.3: construct Leonie in metres (front = -Y).

The sculpted parts live in gesicht.py (head, eyes, arms), haare.py (loose hair,
braids, sequin bow) and kleider.py (both outfits). This file joins them to the
rig, adds the clips and exports the GLB.
"""

import math
import sys
from math import cos, pi, sin
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "figuren")]

import gesicht
import haare
import kleider
from export import export
from stoff import Figure, felt, fleece, paint, strands

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
scene.frame_start, scene.frame_end = 1, 121
scene.unit_settings.system = "METRIC"
sides = [(-1, ".L"), (1, ".R")]


def link(obj):
    scene.collection.objects.link(obj)
    return obj


# The game recognises the materials by name and adds pile, sheen and soft skin.
pile, wool, locks = fleece(), felt(), strands()
mats = {
    "haut": paint("Haut", gesicht.face_paint(), roughness=0.62),
    "auge": paint("Auge", gesicht.eye_paint(), roughness=0.08),
    "glatt": paint("Glatt", roughness=0.6),
    "fleece": paint("Fleece", *pile, roughness=0.95),
    "filz": paint("Filz", *wool, roughness=0.95),
    "futter": paint("Futter", *wool, roughness=0.95),
    "trikot": paint("Trikot", *wool, roughness=0.9, depth=0.7),
    "haar": paint("Haar", *locks, roughness=0.45, cutout=0.38),
    "haarfest": paint("Haarfest", *locks, roughness=0.45),
    "paillette": paint("Paillette", roughness=0.2),
    "perle": paint("Perle", roughness=0.25),
    "satin": paint("Satin", roughness=0.4),
}


def build(name, key, *makers):
    figure = Figure()
    for maker in makers:
        maker(figure, mats)
    count = {}
    for part in figure.parts:
        count[part[3].name] = count.get(part[3].name, 0) + len(part[1])
    print(name, count)
    return figure.mesh(name, key)


common = build(
    "Leonie",
    "leonie.body",
    gesicht.add_head,
    gesicht.add_mouth,
    gesicht.add_eyes,
    gesicht.add_brows,
    gesicht.add_hands,
    kleider.add_bracelet,
)
day = build("Alltag", "leonie.day", kleider.add_day, haare.add_loose)
bow = build("Paillettenschleife", "leonie.bow", haare.add_bow)
witch = build("Mitternachtsblau", "leonie.witch", gesicht.add_bare_arms, kleider.add_witch, haare.add_braided)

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
joint("CapeMid", (0, 0.166, 0.655), "Cape")
joint("CapeHem", (0, 0.204, 0.535), "CapeMid")
joint("Smile", (0, -0.165, 0.916), "Head")
joint("Mouth", (0, -0.165, 0.916), "Head")
joint("PlushSocket", (0, -0.231, 0.41))
joint("Jaw", (0, -0.010, 0.975), "Head")
for s, side in sides:
    # The ball turns with her gaze, the cover closes over it.
    joint("Ball" + side, tuple(gesicht.EYE * (s, 1, 1)), "Head")
    joint("Cover" + side, tuple(gesicht.EYE * (s, 1, 1)), "Head")
    joint("Lid" + side, (s * 0.075, -0.166, 1.022), "Head")
    joint("Eye" + side, (s * 0.075, -0.166, 1.022), "Head")
    joint("Brow" + side, (s * 0.078, -0.166, 1.09), "Head")
    joint("Braid" + side, (s * 0.17, 0.06, 0.96), "Head")
    joint("BraidTip" + side, (s * 0.1835, -0.048, 0.790), "Braid" + side)
    joint("Arm" + side, (s * 0.132, 0, 0.762))
    joint("Fore" + side, (s * 0.177, 0, 0.628), "Arm" + side)
    joint("Hand" + side, (s * 0.201, -0.01, 0.486), "Fore" + side)
    joint("Grip" + side, (s * 0.206, -0.013, 0.456), "Hand" + side)
    joint("Thigh" + side, (s * 0.077, 0, 0.444), "Root")
    joint("Shin" + side, (s * 0.077, 0, 0.263), "Thigh" + side)
bpy.ops.object.mode_set(mode="OBJECT")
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
    bones["CapeMid"].rotation_euler.x = wind * 0.24
    bones["CapeHem"].rotation_euler.x = wind * 0.20
    bones["Smile"].scale.x = smile
    bones["Mouth"].scale.y = max(0.003, speak)
    bones["Mouth"].location.z = 0 if speak else -0.025
    bones["Jaw"].rotation_euler.x = speak * 0.15
    for s, side in sides:
        # The game reads Eye and Mouth as signals, also from the paired clips.
        bones["Eye" + side].scale.y = blink
        bones["Cover" + side].rotation_euler.x = min((1 - blink) * 0.70, gesicht.SHUT)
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
bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "Leonie.blend"), compress=True)
export()
