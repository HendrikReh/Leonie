"""Render a separate Cycles lighting study with the exported game rigs.
Run after opening Kinderzimmer.blend. This does not save the posed characters into the room.
"""

from pathlib import Path

import bpy
from mathutils import Vector

root = Path(__file__).resolve().parents[2]
scene = bpy.context.scene
scene.render.fps = 30
scene.frame_start = 0
scene.frame_end = 1395
for name in ["leonie", "ina"]:
    old = set(scene.objects)
    bpy.ops.import_scene.gltf(filepath=str(root / "assets/pair" / (name + ".glb")))
    for obj in set(scene.objects) - old:
        if obj.type == "ARMATURE":
            print(obj.name, obj.animation_data.action)
        if obj.parent is None:
            obj.location += Vector((-3.42, 2.77, 1.851))
scene.frame_set(1191)
for mat in bpy.data.materials:
    if mat.node_tree is None:
        continue
    nodes = mat.node_tree.nodes
    surface = nodes.get("Principled BSDF")
    if surface is None:
        continue
    cloth = mat.name.split(".")[0] in [
        "Denim",
        "Himbeere",
        "Kirschblüte",
        "Mitternacht",
        "Samt",
        "Wolle",
        "Köper",
        "Vanille",
    ] or mat.name.startswith(("Flor", "cloth"))
    hair = mat.name in ["Kakao", "Seidenglanz", "Kastanie dunkel"]
    if cloth or hair:
        coords = nodes.new("ShaderNodeTexCoord")
        noise = nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 235 if cloth else 74
        bump = nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = 0.29 if cloth else 0.14
        bump.inputs["Distance"].default_value = 0.0024
        links = mat.node_tree.links
        links.new(coords.outputs["Object"], noise.inputs["Vector"])
        links.new(noise.outputs["Fac"], bump.inputs["Height"])
        links.new(bump.outputs["Normal"], surface.inputs["Normal"])
        surface.inputs["Sheen Weight"].default_value = 0.24
        surface.inputs["Roughness"].default_value = 0.81 if cloth else 0.51
    if mat.name == "Honig":
        surface.inputs["Subsurface Weight"].default_value = 0.10
        surface.inputs["Subsurface Scale"].default_value = 0.011
camera = scene.camera
focus = Vector((-3.74, 2.68, 2.69))
camera.location = focus + Vector((0.21, -2.36, 0.41))
camera.rotation_euler = (focus - camera.location).to_track_quat("-Z", "Y").to_euler()
camera.data.lens = 42
camera.data.dof.use_dof = True
camera.data.dof.focus_distance = (focus - camera.location).length
camera.data.dof.aperture_fstop = 1.35
scene.world.color = (0.38, 0.28, 0.24)
bpy.ops.object.light_add(type="AREA", location=(-2.16, 3.54, 4.14))
rim = bpy.context.object
rim.rotation_euler = (focus - rim.location).to_track_quat("-Z", "Y").to_euler()
rim.data.energy = 96
rim.data.color = (1, 0.69, 0.52)
rim.data.size = 1.85
scene.cycles.samples = 20
scene.cycles.max_bounces = 5
scene.render.filepath = str(root / "target/Kuschelmoment.png")
bpy.ops.render.render(write_still=True)
