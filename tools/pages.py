"""Take the pictures and the film for the project page from the game itself, into pages/assets.

just build-playtest && python3 tools/pages.py       records everything offscreen, about 15 minutes
python3 tools/pages.py flug tor                     records only these again
python3 tools/pages.py --encode                     uses the existing recordings

Every recording gets a disposable profile. Family saves and their voices stay out of it. Look at the results
before publishing. When a route has changed, choose other frames below.
"""

import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
SHOTS = ROOT / "target/playtest/pages"
OUT = ROOT / "pages/assets"
ROUTES = {
    "aufwachen": "SCENE", "rutsche": "SLIDE", "haus": "HOME", "spielplatz": "SPIEL", "portal": "PORTAL",
    "klettern": "KLETTER", "runden": "RUNDEN", "zauber": "MAGIC",
}
# Name on the page: route and frame, or a view of the gallery
PICTURES = {
    "umarmung": ("aufwachen", 2580),
    "bett": ("haus", 601),
    "sofa": "-7.2,2.0,5.4@-10.6,0.6,2.6@sofa",
    "portal": ("portal", 721),
    "flug": ("portal", 1201),
    "luna": ("klettern", 1381),
    "fips": ("klettern", 4141),
    "tor": ("klettern", 5341),
    "baer": ("klettern", 7621),
    "verstecken": ("runden", 2881),
    "zimmer": "5.2,3.4,5.6@0.5,0.7,-1.2@room",
    "bauen": "4.6,2.3,4.6@0.8,0.6,1.2@bau",
    "schaumbad": "-@-@wanne-300",
    "schaukel": "-@-@spiel-schaukel-300",
    "sandkasten": "-@-@spiel-backen-120",
}
# Route, first and last frame. The clips fade into each other and the last one into the first.
FILM = [
    ("aufwachen", 2400, 2560), ("rutsche", 90, 250), ("spielplatz", 270, 430), ("portal", 700, 880),
    ("portal", 1000, 1220), ("klettern", 6700, 7000),
]
FADE = 0.4
VOICES = ["Attack", "HideToday", "RiddleKitchen", "Professor"]


def game(name, size, **options):
    folder = SHOTS / name
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    env = os.environ | {"BEVY_ASSET_ROOT": str(ROOT), "LEONIE_DATA_DIR": str(folder), "LEONIE_OFFSCREEN": "1",
                        "LEONIE_PAD_TEST": "1", "LEONIE_SIZE": size} | options
    with open(folder / "log.txt", "w") as log:
        program = ROOT / "target/playtest/release/leonie"
        try:
            done = subprocess.run([program], cwd=ROOT, env=env, stdout=log, stderr=log, timeout=900).returncode == 0
        except subprocess.TimeoutExpired:
            done = False
    pictures = len(list(folder.glob("*.png")))
    print(f"{name}: {pictures} pictures{'' if done else ', the route did not finish'}")
    if not pictures:
        raise SystemExit(f"See {folder / 'log.txt'}")


def route(name, size, clip, folder):
    test = {f"LEONIE_{ROUTES[name]}_TEST": "garden" if name == "runden" else "1"}
    game(folder, size, LEONIE_CLIP=clip, LEONIE_CLEAN="1", **test)


def record(only):
    for name, source in PICTURES.items():
        if only and name not in only:
            continue
        if isinstance(source, str):
            game(f"bild-{name}", "2880x1620", LEONIE_VIEWS=f"{name}@{source}")
        else:
            route(source[0], "2880x1620", f"{source[1]}-{source[1] + 1}/1", f"bild-{name}")
    if not only or "titel" in only:
        game("titel", "1200x630", LEONIE_TITLE_TEST="6", LEONIE_SCREENSHOTS="1")
    if not only or "film" in only:
        for i, (name, first, last) in enumerate(FILM):
            route(name, "1280x720", f"{first}-{last}", f"film-{i}")


def magick(*command):
    subprocess.run(["magick", *map(str, command)], cwd=ROOT, check=True)


def encode():
    OUT.mkdir(parents=True, exist_ok=True)
    for name in PICTURES:
        picture = next((SHOTS / f"bild-{name}").glob("*.png"))
        magick(picture, "-resize", "1440x", "-quality", 82, OUT / f"{name}.webp")
    inputs, steps, length, last = [], [], 0, "0"
    clips = [sorted((SHOTS / f"film-{i}").glob("clip-*.png")) for i in range(len(FILM))]
    clips.append(clips[0][:round(FADE * 30) + 1])
    clips[0] = clips[0][round(FADE * 30):]
    for i, clip in enumerate(clips):
        names = SHOTS / f"film-{i}.txt"
        names.write_text("".join(f"file '{p}'\nduration {1 / 30}\n" for p in clip))
        inputs += ["-f", "concat", "-safe", "0", "-i", str(names)]
        steps.append(f"[{i}]fps=30,trim=end_frame={len(clip)},settb=1/30,setpts=N[c{i}]")
        if i:
            steps.append(f"[{last}][c{i}]xfade=duration={FADE}:offset={length - FADE:.3f}[x{i}]")
            length -= FADE
        length += len(clip) / 30
        last = f"x{i}" if i else "c0"
    steps.append(f"[{last}]format=yuv420p[film]")
    subprocess.run(["ffmpeg", "-y", "-v", "error", *inputs, "-filter_complex", ";".join(steps), "-map", "[film]",
                    "-c:v", "libx264", "-preset", "slow", "-crf", "25", "-movflags", "+faststart", "-an",
                    str(OUT / "film.mp4")], check=True)
    magick(clips[0][0], "-quality", 82, OUT / "film.webp")
    # The icon of the app: the hug with the heart above it
    hug = next((SHOTS / "bild-umarmung").glob("*.png"))
    round_corners = ["-size", "824x824", "xc:none", "-fill", "white", "-draw", "roundrectangle 0,0 823,823 185,185"]
    magick(hug, "-crop", "1330x1330+990+70", "+repage", "-resize", "824x824", "(", *round_corners, ")",
           "-alpha", "off", "-compose", "CopyOpacity", "-composite", "-compose", "over", "-background", "none",
           "-gravity", "center", "-extent", "1024x1024", "-strip", "tools/icon.png")
    magick(hug, "-crop", "1330x1330+990+70", "+repage", "-resize", "180x180", "-strip", OUT / "apple-touch-icon.png")
    magick(SHOTS / "titel/pad-title-6.png", "-strip", "-define", "png:compression-level=9", OUT / "social-preview.png")
    # Lines of the game in a format that every browser plays
    (OUT / "stimmen").mkdir(exist_ok=True)
    for line in VOICES:
        subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", f"assets/voices/{line}.ogg", "-c:a", "aac", "-b:a", "96k",
                        "-movflags", "+faststart", str(OUT / f"stimmen/{line}.m4a")], cwd=ROOT, check=True)
    for file in sorted(OUT.rglob("*.*")):
        print(f"{file.stat().st_size // 1000:6} kB  {file.name}")


if __name__ == "__main__":
    if sys.argv[1:] != ["--encode"]:
        record(sys.argv[1:])
    encode()
