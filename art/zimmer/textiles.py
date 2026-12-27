"""Add repeating textiles to the two local, untextured Blender GLBs.

Run once after copying fresh Blender exports into assets. The original mesh
and animation data remain byte-identical inside the first part of the buffer.
"""

import json
import math
import struct
from pathlib import Path

assets = Path(__file__).resolve().parents[2] / "assets"


def textile(name):
    if name in {
        "Himbeere",
        "Kirschblüte",
        "Denim",
        "Mitternacht",
        "Tinte",
        "Samt",
        "Flieder",
        "Vanille",
        "Mandarine",
        "Moos",
        "Sonne",
        "Naht",
    }:
        return "Fleece", 1.58, 0.93
    if name in {"Wolle", "Köper"}:
        return "Twill", 2.5, 0.96
    if name in {"Kakao", "Kastanie dunkel", "Seidenglanz"}:
        return "Hair", 2.67, 0.68
    if name.startswith("Flor "):
        return "Fleece", 1.6, 0.99
    return None


def pack(path):
    data = path.read_bytes()
    magic, version, size, length, kind = struct.unpack_from("<4sIII4s", data)
    assert (magic, version, size, kind) == (b"glTF", 2, len(data), b"JSON")
    model = json.loads(data[20 : 20 + length])
    if model.get("images"):
        print(path.name, "already textured, skipping")
        return
    assert len(model["buffers"]) == 1 and data[24 + length : 28 + length] == b"BIN\0"
    blob = bytearray(data[28 + length :])
    model["images"] = []
    model["textures"] = []
    indices = {}

    def append(block):
        index = len(model["bufferViews"])
        model["bufferViews"].append(
            {"buffer": 0, "byteOffset": len(blob), "byteLength": len(block)}
        )
        blob.extend(block)
        blob.extend(bytes((-len(blob)) % 4))
        return index

    for mesh in model["meshes"]:
        for primitive in mesh["primitives"]:
            material = model["materials"][primitive["material"]]
            spec = textile(material["name"])
            if not spec:
                continue
            name, scale, roughness = spec
            if name not in indices:
                index = len(indices)
                indices[name] = index
                image = append((assets / "zimmer" / f"{name}.png").read_bytes())
                model["images"].append(
                    {"mimeType": "image/png", "name": name, "bufferView": image}
                )
                model["textures"].append({"source": index})
            attr = primitive["attributes"]
            pos = model["accessors"][attr["POSITION"]]
            assert (
                pos["type"] == "VEC3"
                and pos["componentType"] == 5126
                and "sparse" not in pos
            )
            view = model["bufferViews"][pos["bufferView"]]
            offset = view.get("byteOffset", 0) + pos.get("byteOffset", 0)
            uv = bytearray()
            for i in range(pos["count"]):
                x, y, z = struct.unpack_from(
                    "<fff", blob, offset + i * view.get("byteStride", 12)
                )
                # Break up regular bands on the crown and align the grain
                # with the falling hair below ear level.
                if name == "Hair":
                    x += 0.021 * math.sin(35 * y + 9 * z) + 0.009 * math.cos(
                        53 * x + 13 * y
                    )
                uv.extend(
                    struct.pack("<ff", (x + 0.58 * z) * scale, (y + 0.37 * z) * scale)
                )
            attr["TEXCOORD_0"] = len(model["accessors"])
            model["accessors"].append(
                {
                    "bufferView": append(uv),
                    "componentType": 5126,
                    "count": pos["count"],
                    "type": "VEC2",
                }
            )
            pbr = material["pbrMetallicRoughness"]
            pbr["baseColorTexture"] = {"index": indices[name]}
            pbr["roughnessFactor"] = roughness
    model["buffers"][0]["byteLength"] = len(blob)
    text = json.dumps(model, separators=(",", ":"), ensure_ascii=False).encode()
    text += b" " * ((-len(text)) % 4)
    header = struct.pack(
        "<4sIII4s", magic, version, 28 + len(text) + len(blob), len(text), kind
    )
    tmp = path.with_suffix(".glb.tmp")
    tmp.write_bytes(header + text + struct.pack("<I4s", len(blob), b"BIN\0") + blob)
    tmp.replace(path)
    print(path.name, list(indices))


if __name__ == "__main__":
    pack(assets / "leonie/Leonie.glb")
    pack(assets / "ina/Ina.glb")
