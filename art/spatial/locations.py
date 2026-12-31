"""Authored metre-space anchors. Offsets in the garden and glade are local."""

import json
import math
from pathlib import Path


def unique(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError(f"duplicate id {key}")
        result[key] = value
    return result


def load(key):
    return json.loads(
        (Path(__file__).parent / "layout" / f"{key}.json").read_text(encoding="utf-8"),
        object_pairs_hook=unique,
    )


def box(key, center, size):
    return {"id": key, "shape": "box", "center": center, "size": size}


def bedroom():
    data = load("bedroom")
    d = data["dimensions"]
    x, y = d["DEN"], d["BED"]
    run = d["RUN"]
    proxies = [box("bed", [x, y - 0.15, -3], [4.6, 0.30, 2.4])]
    for side, s in (("left", -1), ("right", 1)):
        proxies.append(box(side, [x + s * 2.22, 0.76, -3], [0.16, 1.52, 2.4]))
        proxies.append(box(side + ".front", [x + s * 1.52, 0.76, -1.89], [1.56, 1.52, 0.18]))
    slide = box(
        "slide",
        [d["SLIDE"], y * 0.5 - 0.04, d["EDGE"] + run * 0.5],
        [1.16, 0.1, math.hypot(y, run)],
    )
    slide["pitch"] = math.atan2(y, run)
    return {
        "space": "world",
        "dimensions": d,
        "proxies": proxies + [slide],
        "spawn": d["SPAWN"],
        "navigation": {"sparks": data["sparks"], "exit": d["EXIT"]},
        "interactions": {"tent": d["TENT"], "ladder": d["LADDER"]},
        "camera": {"room": d["ROOM_VIEW"], "tent": d["TENT_VIEW"]},
        "bindings": {"floor": "Dielen", "bed": "Bettdecke"},
    }


def home():
    data = load("home")
    d = data["dimensions"]
    proxies = [
        {"id": f"wall.{i}", "shape": "wall", "footprint": row}
        for i, row in enumerate(data["walls"])
    ]
    for i, (x, z, w, l, h) in enumerate(data["pieces"]):
        proxies.append(box(f"piece.{i}", [x, h / 2, z], [w, h, l]))
    return {
        "space": "world",
        "dimensions": d,
        "proxies": proxies,
        "spawn": [-1.9, 0.01, d["HALL"]],
        "navigation": data["doors"],
        "interactions": {"seat": d["SOFA"], "glass": data["doors"]["Glass"]},
        "camera": {"room": d["HOME_VIEW"], "tight": d["TIGHT_VIEW"]},
        "bindings": {"floor": "Boden", "table": "Esstisch"},
    }


def garden():
    data = load("garden")
    d = data["dimensions"]
    proxies = [
        box(key, d[p] if isinstance(p, str) else p, size)
        for key, (p, size) in data["solids"].items()
    ]
    return {
        "space": "garden",
        "dimensions": d,
        "proxies": proxies,
        "spawn": d["RETURN_AT"],
        "navigation": {"gate": d["GATE"], "caps": d["CAPS"]},
        "interactions": {"stone": d["STONE"], "arch": d["ARCH"], "buds": d["BUDS"]},
        "camera": {"garden": d["GARDEN_VIEW"]},
        "bindings": {"tree": "Apfelholz"},
    }


def island():
    data = load("island")
    d = data["dimensions"]
    return {
        "space": "world",
        "dimensions": d,
        "spawn": d["LAND"],
        "proxies": [
            {"id": "island", "shape": "disc", "center": d["CENTER"], "radius": d["EDGE_RADIUS"]},
            {"id": "trunk", "shape": "disc", "center": d["TREE"], "radius": d["TRUNK_RADIUS"]},
            {
                "id": "crown",
                "shape": "ellipsoid",
                "center": data["crown"][0],
                "radii": data["crown"][1],
            },
        ],
        "navigation": {
            "steps": data["steps"],
            "ellipse": data["half"],
            "branches": data["branches"],
        },
        "interactions": {"apple": d["BACK"], "gate_from_tree": data["gate"]},
        "camera": {"island": d["ISLAND_VIEW"], "focus": d["ISLAND_FOCUS"]},
        "bindings": {"floor": "Inselboden", "tree": "Inselherzbaum", "gate": "Torkranz"},
    }


def glade():
    data = load("glade")
    d = data["dimensions"]
    return {
        "space": "glade",
        "dimensions": d,
        "spawn": d["DOOR"],
        "proxies": [
            {"id": f"bear.{i}", "shape": "ellipsoid", "center": p, "radii": r}
            for i, (p, r) in enumerate(data["bodies"])
        ],
        "navigation": {"ina": d["INA"], "mark": d["MARK"], "walk": d["WALK"]},
        "interactions": {"door": d["DOOR"], "flower_angles": data["turns"]},
        "camera": {"glade": d["GLADE_VIEW"]},
        "bindings": {"floor": "Lichtungsboden", "bear": "Moosrücken", "gate": "Torbett"},
    }


def blocks():
    b = load("blocks")
    return {
        "space": "world",
        "dimensions": b,
        "spawn": b["CHEST"],
        "proxies": [
            dict(
                box("chest", [b["CHEST"][0], 0.48, b["CHEST"][2]], [1.34, 0.96, 0.84]),
                yaw=b["turn"] - math.pi / 2,
            )
        ],
        "navigation": {"cell": b["U"]},
        "interactions": {"hinge": b["HINGE"]},
        "camera": {"board": b["BOARD"]},
        "bindings": {"beam": "Balken1", "arch": "Bogen1"},
    }
