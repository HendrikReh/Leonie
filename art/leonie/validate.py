"""Independent GLB contract check. Standard Python, no Blender dependencies."""

import json
import math
import struct
from collections import Counter
from pathlib import Path

FILES = {
    "Leonie.glb": {
        "leonie.rig",
        "leonie.body",
        "leonie.day",
        "leonie.bow",
        "leonie.witch",
    }
}
CLIPS = {"Idle", "Wave", "Run", "Jump", "Carry", "Hug", "Slide", "Magic"}
ANCHORS = {"Grip.L", "Grip.R", "PlushSocket"}


def read(path):
    data = path.read_bytes()
    magic, version, length, n, kind = struct.unpack_from("<4sIII4s", data)
    if (magic, version, length, kind) != (b"glTF", 2, len(data), b"JSON"):
        raise ValueError("Broken GLB header")
    return json.loads(data[20 : 20 + n])


def check(doc, name):
    nodes = doc["nodes"]
    ids = [n["extras"]["game_id"] for n in nodes if "game_id" in n.get("extras", {})]
    if Counter(ids) != Counter(FILES[name]):
        raise ValueError(f"Unexpected, duplicate or missing ID in {ids}")
    if not doc.get("materials") or any(
        "uri" in v for k in ("buffers", "images") for v in doc.get(k, [])
    ):
        raise ValueError("Materials and content must be embedded")
    for n in nodes:
        values = (
            v
            for k in ("matrix", "scale", "rotation", "translation")
            for v in n.get(k, [])
        )
        if not all(map(math.isfinite, values)) or min(n.get("scale", [1])) <= 0:
            raise ValueError("Invalid transform")
    by_id = {
        n["extras"]["game_id"]: n for n in nodes if "game_id" in n.get("extras", {})
    }
    actions = doc.get("animations", [])
    if Counter(a.get("name") for a in actions) != Counter(CLIPS) or any(
        not a.get("channels") for a in actions
    ):
        raise ValueError("Check required animation clips")
    for tag in FILES[name] - {"leonie.rig"}:
        part = by_id[tag]
        if "mesh" not in part or "skin" not in part:
            raise ValueError(f"{tag} needs a skinned mesh")
        joints = {nodes[j]["name"] for j in doc["skins"][part["skin"]]["joints"]}
        if not ANCHORS <= joints:
            raise ValueError("Missing anchors")
        if (
            not {
                "Root",
                "Spine",
                "Head",
                "Eye.L",
                "Eye.R",
                "Hand.L",
                "Hand.R",
                "Hair",
                "Braid.L",
                "Braid.R",
                "Cape",
                "CapeMid",
                "CapeHem",
                "BraidTip.L",
                "BraidTip.R",
                "Jaw",
                "Cover.L",
                "Cover.R",
                "HatTip",
            }
            <= joints
        ):
            raise ValueError("Missing bones")
    for action in actions:
        if action["name"] in ("Jump", "Run") and not any(
            nodes[c["target"]["node"]]["name"] == "HatTip"
            and c["target"]["path"] == "rotation"
            for c in action["channels"]
        ):
            raise ValueError("Missing hat movement")


def validate(path):
    check(read(path), path.name)
    print("Valid", path.name)


if __name__ == "__main__":
    for name in FILES:
        validate(Path(__file__).resolve().parents[2] / "assets" / "leonie" / name)
