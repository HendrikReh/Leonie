"""Re-export edited source without rebuilding the model or altering the .blend."""

import sys
import tempfile
from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from validate import FILES, validate


def export(destination=None):
    objects = [o for o in bpy.context.scene.objects if "game_id" in o]
    ids = [o["game_id"] for o in objects]
    if len(set(ids)) != len(ids) or set(ids) != set.union(*FILES.values()):
        raise ValueError(f"Check required game IDs: {ids}")
    assets = destination or HERE.parents[1] / "assets" / "leonie"
    assets.mkdir(exist_ok=True, parents=True)
    # Keep the atomic replace on the destination volume, including external drives.
    with tempfile.TemporaryDirectory(dir=assets.parent) as tmp:
        write_glbs(objects, Path(tmp), assets)


def write_glbs(objects, stage, assets):
    for name, wanted in FILES.items():
        bpy.ops.object.select_all(action="DESELECT")
        for o in objects:
            if o["game_id"] in wanted:
                o.hide_set(False)
                o.select_set(True)
        path = stage / name
        bpy.ops.export_scene.gltf(
            filepath=str(path),
            use_selection=True,
            export_format="GLB",
            export_extras=True,
            export_vertex_color="ACTIVE",
            export_yup=True,
            export_animations=True,
            export_animation_mode="NLA_TRACKS",
            export_optimize_animation_size=False,
            export_force_sampling=True,
        )
        validate(path)
    for name in FILES:
        (stage / name).replace(assets / name)


if __name__ == "__main__":
    export()
