"""Rebuild the flat with Blender -b --factory-startup --python art/wohnung/build.py.
Coordinates follow the game. raum.py builds the shell and the front of the house,
wohnen.py the living and dining room, kueche.py the kitchen and the back rooms,
eltern.py the parents' room, bad.py the bathroom and the guest toilet.
"""

import sys
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from bausteine import export, fresh  # noqa: E402

fresh()
import raum  # noqa: E402

raum.all_pieces()
for name in ("wohnen", "kueche", "eltern", "bad"):
    if (HERE / f"{name}.py").exists():
        __import__(name).all_pieces()
total = 0
for o in bpy.context.scene.objects:
    o["game_id"] = f"wohnung.{o.name}"
    o.data.name = o.name
    total += sum(len(p.vertices) - 2 for p in o.data.polygons)
print("Dreiecke", total)
export(HERE.parents[1] / "assets/wohnung/Wohnung.glb", HERE / "Wohnung.blend", uv=False)
