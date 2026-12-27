"""Independent GLB contract check. Standard Python, no Blender dependencies."""

import json
import math
import struct
from collections import Counter
from pathlib import Path

FILES = {"Ina.glb": {"ina.rig", "ina.body"}}
CLIPS = {"Plush", "Carry", "Wake", "Talk", "Run", "Hug", "Sleep"}
ANCHORS = {"Carry.L", "Carry.R", "Hug"}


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
    body = by_id["ina.body"]
    if "mesh" not in body or "skin" not in body:
        raise ValueError("Missing skin or mesh")
    joints = {nodes[j]["name"] for j in doc["skins"][body["skin"]]["joints"]}
    if not ANCHORS <= joints:
        raise ValueError("Missing anchors")
    if (
        not {
            "Body",
            "Head",
            "Mouth",
            "Scarf",
            "Eye.L",
            "Eye.R",
            "Arm.L",
            "Arm.R",
            "Fore.L",
            "Fore.R",
            "Leg.L",
            "Leg.R",
            "Shin.L",
            "Shin.R",
        }
        <= joints
    ):
        raise ValueError("Missing rig bones")


def validate(path):
    check(read(path), path.name)
    print("Valid", path.name)


if __name__ == "__main__":
    for name in FILES:
        validate(Path(__file__).resolve().parents[2] / "assets" / "ina" / name)
