"""Shared GLB sidecars for Blender exports and offline validation."""

import argparse
import json
import struct
from pathlib import Path

import locations
from locations import unique

import playground

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SCHEMA = 1
SOURCES = {
    "home": ("wohnung/Wohnung.glb", locations.home),
    "bedroom": ("zimmer/Kinderzimmer.glb", locations.bedroom),
    "garden": ("garten/Apfelgarten.glb", locations.garden),
    "island": ("insel/Herzinsel.glb", locations.island),
    "glade": ("lichtung/Lichtung.glb", locations.glade),
    "blocks": ("bausteine/Bausteine.glb", locations.blocks),
    "playground": ("spielplatz/Spielplatz.glb", playground.definition),
}
REQUIRED = {
    "home": {
        "camera": ("room", "tight"),
        "interactions": ("seat", "glass"),
        "navigation": ("Bedroom", "Glass", "Pantry", "Entry", "Parents", "Bath", "Guest"),
    },
    "bedroom": {
        "camera": ("room", "tent"),
        "interactions": ("tent", "ladder"),
        "navigation": ("exit", "sparks"),
    },
    "garden": {
        "camera": ("garden",),
        "interactions": ("arch", "buds", "stone"),
        "navigation": ("caps", "gate"),
    },
    "island": {
        "camera": ("island", "focus"),
        "interactions": ("apple", "gate_from_tree"),
        "navigation": ("steps", "ellipse"),
    },
    "glade": {
        "camera": ("glade",),
        "interactions": ("door", "flower_angles"),
        "navigation": ("ina", "mark", "walk"),
    },
    "blocks": {"camera": ("board",), "interactions": ("hinge",), "navigation": ("cell",)},
    "playground": {
        "camera": ("swing", "sand_offset"),
        "interactions": ("seat", "tower", "sand", "treasure"),
        "navigation": ("ina", "deck", "slide"),
    },
}


def glb(path):
    with path.open("rb") as stream:
        magic, version, length, size, tag = struct.unpack("<4sIIII", stream.read(20))
        if (magic, version, length, tag) != (b"glTF", 2, path.stat().st_size, 0x4E4F534A):
            raise ValueError(f"bad GLB {path}")
        data = json.loads(stream.read(size), object_pairs_hook=unique)
        binary = stream.tell() + 8
        textures = []
        for image in data.get("images", []):
            view = data["bufferViews"][image["bufferView"]]
            stream.seek(binary + view.get("byteOffset", 0))
            header = stream.read(24)
            if header[1:4] != b"PNG":
                raise ValueError(f"expected embedded PNG in {path}")
            textures.append(list(struct.unpack(">II", header[16:24])))
    nodes = {}
    for node in data["nodes"]:
        name = node["name"]
        if name in nodes:
            raise ValueError(f"duplicate GLB node {name}")
        parts = data["meshes"][node["mesh"]]["primitives"] if "mesh" in node else []
        count = 0
        bounds = []
        surfaces = set()
        for part in parts:
            if part.get("mode", 4) != 4:
                raise ValueError("non-triangular primitive")
            position = data["accessors"][part["attributes"]["POSITION"]]
            bounds.append(position)
            count += (data["accessors"][part["indices"]] if "indices" in part else position)[
                "count"
            ] // 3
            if "material" in part:
                surfaces.add(data["materials"][part["material"]]["name"].split()[0])
        box = (
            [
                [f(b[k][i] for b in bounds) for i in range(3)]
                for k, f in (("min", min), ("max", max))
            ]
            if bounds
            else []
        )
        transform = {
            k: node[k] for k in ("matrix", "translation", "rotation", "scale") if k in node
        }
        nodes[name] = {
            "game_id": node.get("extras", {}).get("game_id"),
            "transform": transform,
            "bounds": box,
            "triangles": count,
            "materials": sorted(surfaces),
            "children": sorted(data["nodes"][i]["name"] for i in node.get("children", [])),
        }
    return {
        "nodes": nodes,
        "textures": sorted(textures),
        "materials": len(data["materials"]),
        "triangles": sum(n["triangles"] for n in nodes.values()),
    }


def validate(m):
    key = m["location"]
    if m["schema"] != SCHEMA or key not in SOURCES:
        raise ValueError("unsupported schema or location")
    for field in ("spawn", "proxies", "camera", "interactions", "navigation", "bindings"):
        if not m.get(field):
            raise ValueError(f"missing {field}")
    for field, names in REQUIRED[key].items():
        for name in names:
            if name not in m[field]:
                raise ValueError(f"missing {field}.{name}")
    unique((p["id"], p) for p in m["proxies"])
    nodes = m["model"]["nodes"]
    unique((n["game_id"], n) for n in nodes.values() if n["game_id"] is not None)
    if key in ("home", "bedroom"):
        prefix = "wohnung." if key == "home" else "zimmer."
        required = (
            (
                *(f"Tuer.{d}" for d in ("Bedroom", "Pantry", "Entry", "Parents", "Bath", "Guest")),
                *(f"Glas.{i}" for i in range(3)),
            )
            if key == "home"
            else ("Hochbett", "Auge.L", "Auge.R", "Holzkatze")
        )
        if not set(required).issubset(nodes):
            raise ValueError(f"missing {key} model")
        for name, node in nodes.items():
            if node["game_id"] != prefix + name:
                raise ValueError(f"invalid game_id for {name}")
    for node in m["bindings"].values():
        if node not in m["model"]["nodes"]:
            raise ValueError(f"unbound GLB node {node}")
    for p in m["proxies"]:
        shape = p["shape"]
        if shape == "hull":
            if len(p["size"]) < 4 or any(len(point) != 3 for point in p["size"]):
                raise ValueError("invalid hull")
            continue
        if shape == "wall":
            sizes = p["footprint"][2:]
        elif shape in ("box", "cylinder"):
            sizes = p["size"]
        elif shape == "disc":
            sizes = [p["radius"]]
        elif shape == "ellipsoid":
            sizes = p["radii"]
        else:
            raise ValueError("unknown shape")
        if min(sizes) <= 0:
            raise ValueError("empty collider")
    if key == "playground":
        # Ground clearance and support dimensions on the actual exported meshes.
        boxes = m["model"]["nodes"]
        d = m["dimensions"]
        if (
            abs(boxes["Schaukelgestell"]["bounds"][1][1] - d["SWING"][1] - 0.112) > 0.01
            or abs(boxes["Schaukelsitz1"]["bounds"][0][1] + d["ROPE"] + 0.08) > 0.01
            or abs(boxes["Schatzschale"]["bounds"][1][0] - 0.70) > 0.01
        ):
            raise ValueError("playground scale mismatch")
    json.dumps(m, allow_nan=False)


def generate(key, path):
    asset, build = SOURCES[key]
    m = dict(schema=SCHEMA, location=key, asset=asset, model=glb(path), **build())
    validate(m)
    return m


def normalized(value):
    if isinstance(value, dict):
        return {k: normalized(v) for k, v in value.items()}
    if isinstance(value, (tuple, list)):
        return [normalized(v) for v in value]
    if isinstance(value, float):
        return round(value, 6) or 0
    return value


def encode(value):
    return (
        json.dumps(
            normalized(value),
            sort_keys=True,
            ensure_ascii=False,
            allow_nan=False,
            separators=(",", ":"),
        )
        + "\n"
    )


def exported(key, path):
    if path.resolve() == (ROOT / "assets" / SOURCES[key][0]).resolve():
        output = HERE / "generated" / f"{key}.json"
    else:
        output = path.with_suffix(".json")
    output.write_text(encode(generate(key, path)), encoding="utf-8")


def sidecar(path):
    for key, (asset, _) in SOURCES.items():
        if Path(asset).name == path.name:
            exported(key, path)
            return


def verify_pilot(path):
    ref = normalized(generate("playground", ROOT / "assets" / SOURCES["playground"][0]))
    new = normalized(generate("playground", path))
    if new != json.loads(path.with_suffix(".json").read_text()):
        raise ValueError("sidecar does not match re-export")
    # Procedural rims can vary by a fraction of a millimetre. All bindings,
    # materials, transforms, triangle counts and authored proxies must match.
    for name, node in ref["model"]["nodes"].items():
        left = node.pop("bounds")
        right = new["model"]["nodes"][name].pop("bounds")
        if any(
            abs(a - b) > 0.0001
            for x, y in zip(left, right, strict=True)
            for a, b in zip(x, y, strict=True)
        ):
            raise ValueError(f"{name} moved")
    if ref != new:
        raise ValueError("GLB contract differs")


def main():
    import rust

    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--pilot", type=Path)
    opt = parser.parse_args()
    if opt.pilot:
        verify_pilot(opt.pilot)
    for key, (asset, _) in SOURCES.items():
        m = generate(key, ROOT / "assets" / asset)
        outputs = {
            HERE / "generated" / f"{key}.json": encode(m),
            ROOT / "src" / "generated" / f"{key}.rs": rust.compile_module(m),
        }
        for file, text in outputs.items():
            if opt.write:
                file.write_text(text, encoding="utf-8")
            elif file.read_text(encoding="utf-8") != text:
                raise ValueError(f"stale spatial contract {file}")
        print(
            key,
            len(m["model"]["nodes"]),
            "nodes,",
            m["model"]["triangles"],
            "triangles,",
            len(m["proxies"]),
            "proxies",
        )


if __name__ == "__main__":
    main()
