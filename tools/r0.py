"""R0 comparison runs. Run each driver with a disposable profile on macOS."""
import argparse
import collections
import hashlib
import json
import math
import os
from pathlib import Path
import re
import statistics
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
# Use world-space coordinates for free cameras. The last view stages the fully lit clearing as a stress proxy.
VIEWS = [
    "bedroom@0,4,7@-2,1,-1@room",
    "tent@4,3.8,5.2@4,0.8,-1.95@room",
    "apartment@-9.57,5,7.5@-9.57,0.8,1.66@home",
    "garden@-6.6,4,-3.3@-6.6,1,-13@garden",
    "playground@-@-@spiel-schaukel-300",
    "building@3,4,8@1,0.5,2@bau",
    "portal@145,0.8,4@145,0.8,0@tunnel",
    "heart-tree@91,4,13.4@91,3.15,0@island",
    "clearing@-@-@licht/0,3.6,1",
    "stress@-@-@licht/0,3.6,2",
]
GALLERY = [
    "den-bow@-@-@den/-3.85,-3.1,3.14",
    "den-toy@-@-@den/-3.85,-3.1,3.14#5",
    "den-brick@-@-@den/-3.85,-3.1,3.14#b17",
    "wood-cat@-0.8,1.10,1.75@-1.10,0.84,-1.51@room",
    "luna@-@-@luna-1300",
    "bear@-@-@baer-300",
    *VIEWS,
]
ROUTES = {
    "opening": {},  # First keyboard, then injected controller.
    "mouse": {"MOUSE_TEST": "1"},
    "gallery": {"VIEWS": ";".join(GALLERY), "HOLD": "90"},
    "title": {"TITLE_TEST": "1,8"},
    "room": {"ROOM_TEST": "1"},
    "scene-pad": {"SCENE_TEST": "1", "PAD_TEST": "1"},
    "camera": {"LOOK_TEST": "1", "PAD_TEST": "1"},
    "slide": {"SLIDE_TEST": "1", "PAD_TEST": "1"},
    **{name.lower(): {name + "_TEST": "1"} for name in (
        "TOYS", "BAU", "HOME", "SPIEL", "SCENE", "MAGIC",
        "GLIDE", "LUMIES", "PORTAL", "KLETTER"
    )},
    **{"games-" + area: {"RUNDEN_TEST": area, "SEED": "3"}
       for area in ("room", "home", "garden")},
}


EXPECTED = {
    "gallery": [v.split("@")[0] for v in GALLERY],
    "title": ["keys-title-" + name for name in ("1", "8", "rows", "settings", "start", "room")],
    "room": ("door gallery loft hoodie face tent teddy craft pillows witch friends ina "
             "witch-face apple-garden night night-hoodie night-loft night-teddy").split(),
    **{route: [device + "-" + name for name in
               "heart glow band bloom stir sneeze ina wish hugback another-hug".split()]
       for route, device in (("scene", "keys"), ("scene-pad", "pad"))},
    "opening": [device + "-" + name for device in ("keys", "pad")
                for name in ("heart", "bloom", "ina", "hugback", "another-hug")],
    "kletter": ["keys-nest", "keys-oben"],
}


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def inventory():
    """Report source mesh counts, not visible or shadow pass triangle counts."""
    files = subprocess.check_output(["git", "ls-files", "-z", "assets"], cwd=ROOT)
    sizes = collections.Counter()
    counts = collections.Counter()
    models = {}
    for raw in files.split(b"\0"):
        if not raw:
            continue
        file = ROOT / os.fsdecode(raw)
        sizes[file.suffix] += file.stat().st_size
        counts[file.suffix] += 1
        if file.suffix != ".glb":
            continue
        with file.open("rb") as stream:
            magic, version, _, size, kind = struct.unpack("<4sIII4s", stream.read(20))
            if (magic, version, kind) != (b"glTF", 2, b"JSON"):
                raise ValueError(file)
            scene = json.loads(stream.read(size))
        triangles = 0
        for mesh in scene.get("meshes", []):
            for part in mesh["primitives"]:
                mode = part.get("mode", 4)
                accessor = part.get("indices", part["attributes"]["POSITION"])
                n = scene["accessors"][accessor]["count"]
                if mode == 4:
                    triangles += n // 3
                elif mode in (5, 6):
                    triangles += max(0, n - 2)
        models[str(file.relative_to(ROOT))] = dict(
            triangles=triangles, meshes=len(scene.get("meshes", [])),
            materials=len(scene.get("materials", [])), images=len(scene.get("images", [])),
            skins=len(scene.get("skins", [])), bytes=file.stat().st_size,
        )
    return dict(counts=counts, bytes=sizes, models=models)


def run(binary, folder, switches):
    folder.mkdir()
    env = {k: v for k, v in os.environ.items() if not k.startswith("LEONIE_")}
    env.update({"LEONIE_" + k: str(v) for k, v in switches.items()})
    env.update(LEONIE_DATA_DIR=str(folder), BEVY_ASSET_ROOT=str(ROOT))
    (folder / "options.json").write_text(json.dumps(switches, indent=2))
    print(folder, flush=True)
    with (folder / "run.log").open("w") as log:
        proc = subprocess.run(
            ["/usr/bin/time", "-l", str(binary)], cwd=ROOT, env=env,
            stdout=log, stderr=subprocess.STDOUT,
        )
    output = (folder / "run.log").read_text()
    if proc.returncode or "Empty screenshot after retries" in output:
        raise RuntimeError(f"Failed route or empty capture. Inspect {folder}/run.log")
    return output


def verify_frames(folder, expected=()):
    images = sorted(folder.glob("*.png"))
    missing = set(expected) - {p.stem for p in images}
    if not images or missing:
        raise ValueError(f"{folder} has missing captures {sorted(missing)}")
    rows = []
    for path in images:
        fields = subprocess.check_output(
            ["magick", str(path), "-colorspace", "gray", "-format",
             "%w %h %[fx:standard_deviation]", "info:"], text=True,
        ).split()
        width, height, deviation = map(float, fields)
        if min(width, height) < 1 or not deviation > 0.001:
            raise ValueError(f"Blank or invalid capture {path}")
        # Fade and veil frames can have slight variation yet hide the subject.
        rows.append(dict(file=path.name, sha256=digest(path), gray_sd=deviation,
                         low_contrast=deviation < 0.035, width=int(width), height=int(height)))
    (folder / "captures.json").write_text(json.dumps(rows, indent=2))


def capture(binary, root, names):
    errors = []
    (root / "routes.json").write_text(json.dumps(names))
    for name in names:
        folder = root / name
        shots = name in EXPECTED
        switches = dict(ROUTES[name], OFFSCREEN="1")
        if shots:
            switches["SCREENSHOTS"] = "1"
        try:
            run(binary, folder, switches)
        except RuntimeError as error:
            # A late assertion can follow an otherwise valid sequence.
            # Preserve the nonzero status even if all images are usable.
            print(error, flush=True)
            errors.append(name)
        try:
            if shots:
                verify_frames(folder, EXPECTED[name])
        except (ValueError, subprocess.CalledProcessError) as error:
            print(error, flush=True)
            if name not in errors:
                errors.append(name)
        (root / "failures.json").write_text(json.dumps(errors))
    if errors:
        raise SystemExit(f"Review failed routes: {errors}")
    (root / "complete").touch()


def stats(samples):
    ordered = sorted(samples)
    if len(ordered) < 60 or not all(math.isfinite(x) and x > 0 for x in ordered):
        raise ValueError(f"Invalid frame sample set (n={len(samples)})")
    return dict(n=len(samples), median=statistics.median(ordered),
                p95=ordered[math.ceil(0.95 * len(samples)) - 1],
                p99=ordered[math.ceil(0.99 * len(samples)) - 1],
                over_16_67=sum(t > 16.67 for t in ordered))


def measure(binary, root):
    # The gallery clock waits for model loading. Discard transitions and readbacks.
    cases = {
        "title": {"TITLE_TEST": "15"},
        "gallery": {"VIEWS": ";".join(VIEWS), "HOLD": "200"},
        "awakening": {"SCENE_TEST": "1", "PAD_TEST": "1"},
    }
    runs = []
    for repeat in range(1, 4):
        for case, switches in cases.items():
            folder = root / f"{case}-{repeat}"
            log = run(binary, folder, dict(switches, R0_TIMING="1"))
            if case == "gallery" and "R0_TUNNEL_CAPTURE " not in log:
                raise ValueError(f"Missing in-flight portal capture in {folder}")
            if case == "awakening" and "R0_AWAKENING_COMPLETE" not in log:
                raise ValueError(f"Missing restored awakening in {folder}")
            data = collections.defaultdict(list)
            for name, value in re.findall(r"^R0_FRAME (\S+) (\d+)$", log, re.M):
                data[name].append(int(value) / 1e6)
            wanted = {v.split("@")[0] for v in VIEWS} if case == "gallery" else {case}
            if set(data) != wanted:
                raise ValueError(f"Expected {wanted}, got {set(data)} in {folder}")
            rss = re.search(r"(\d+)\s+maximum resident set size", log)
            if rss is None:
                raise ValueError(f"Missing peak RSS in {folder}")
            window = re.search(r"^R0_WINDOW (.+)$", log, re.M)
            if window is None or (runs and window[1] != runs[0]["window"]):
                raise ValueError(f"Missing or changed window size in {folder}")
            runs.append(dict(case=case, repeat=repeat, window=window[1],
                             peak_rss_bytes=int(rss[1]),
                             frames_ms={k: stats(v) for k, v in data.items()}))
            (root / "measurements.json").write_text(json.dumps(runs, indent=2))
    (root / "complete").touch()
    print("Windowed frame intervals only. See each run.log for raw samples.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["capture", "inventory", "measure"])
    parser.add_argument("routes", nargs="*", help=", ".join(ROUTES))
    args = parser.parse_args()
    if args.routes and (args.command != "capture" or not set(args.routes) <= ROUTES.keys()
                        or len(args.routes) != len(set(args.routes))):
        parser.error("Use distinct route names with capture only")
    if args.command == "inventory":
        print(json.dumps(inventory(), indent=2))
        return
    kind = "playtest" if args.command == "capture" else "benchmark"
    binary = ROOT / "target" / kind / "release" / "leonie"
    report = ROOT / "target" / "reports"
    report.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix=args.command + "-", dir=report))
    print(root, flush=True)
    (root / "binary.sha256").write_text(digest(binary) + "\n")
    if args.command == "capture":
        capture(binary, root, args.routes or list(ROUTES))
    else:
        measure(binary, root)


if __name__ == "__main__":
    main()
