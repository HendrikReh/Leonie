"""Build the standalone Mac app and check everything in it.

python3 tools/package.py            app for this Mac in target/package, signed ad hoc
python3 tools/package.py --release  signed with Developer ID, notarized by Apple, as a ZIP for download

The release needs a clean checkout, a dated section in CHANGELOG.md, the certificate and, once,
xcrun notarytool store-credentials. NOTARY_PROFILE names another profile. Nothing is uploaded to GitHub.
"""

import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target/package"
NAME = "Leonie & Ina"
BUNDLE = "io.github.hendrikreh.leonie"
# Voices, music, sounds and signs are part of the program. The app gets exactly these files besides it.
ASSETS = """
bausteine/Bausteine.glb bausteine/Karte1.png bausteine/Karte2.png bausteine/Karte3.png bausteine/Karte4.png
bausteine/Karte5.png bausteine/Karte6.png eule/Eule.glb freunde/Freunde.glb garten/Apfelgarten.glb ina/Ina.glb
insel/Herzinsel.glb leonie/Leonie.glb lichtung/Lichtung.glb pair/ina.glb pair/leonie.glb requisiten/Requisiten.glb
schatten/Schattenlinge.glb shaders/figuren.wesl shaders/himmel.wesl shaders/schweben.wesl shaders/welt.wesl
spielplatz/Spielplatz.glb titel/Titel.glb welt/Muster.png wohnung/Wohnung.glb zimmer/Kinderzimmer.glb
""".split()
CREDITS = """<meta charset="utf-8">
<div style="font: 11px -apple-system; text-align: center">
<p>Ein Entdeckungsspiel für Kinder ab sieben Jahren.</p>
<p>Kostenlos für nichtkommerzielle Zwecke. Lizenz und Drittlizenzen liegen in der App.</p>
<p>Ohne Internet, Konto und Werbung. Spielstände bleiben auf diesem Mac.</p>
<p>Gebaut mit Rust, Bevy und Blender.</p>
</div>
"""


def run(*command, **options):
    return subprocess.run([str(c) for c in command], cwd=ROOT, check=True, text=True, **options)


def output(*command):
    return run(*command, stdout=subprocess.PIPE).stdout.strip()


def candidate(version):
    """Refuse a release that nobody could reproduce later."""
    if output("git", "status", "--porcelain", "--untracked-files=all"):
        raise SystemExit("Commit or set aside local changes before a release.")
    if output("git", "tag", "--list", f"v{version}"):
        raise SystemExit(f"The tag v{version} exists already. Raise the version in Cargo.toml.")
    first = re.search(r"^## (.+)$", (ROOT / "CHANGELOG.md").read_text(), re.M)
    if not first or not re.fullmatch(rf"{re.escape(version)} · \d\d\.\d\d\.\d{{4}}", first[1]):
        raise SystemExit(f"CHANGELOG.md must begin with a dated section for {version}.")


def program():
    """The regular game without test features, private paths and symbols"""
    home, cargo = Path.home(), Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    flags = [f"--remap-path-prefix={a}={b}" for a, b in ((home, "~"), (cargo, "cargo"), (ROOT, "leonie"))]
    env = os.environ | {
        "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags),
        "CARGO_PROFILE_RELEASE_STRIP": "symbols",
        "LEONIE_PACKAGE": "1",
        "MACOSX_DEPLOYMENT_TARGET": "13.0",
    }
    run("cargo", "build", "--release", "--locked", "--target-dir", OUT / "build", env=env)
    return OUT / "build/release/leonie"


def icon(to):
    with tempfile.TemporaryDirectory(suffix=".iconset", dir=OUT) as folder:
        for size in (16, 32, 128, 256, 512):
            for scale, ending in ((1, ""), (2, "@2x")):
                file = Path(folder) / f"icon_{size}x{size}{ending}.png"
                run("sips", "-z", size * scale, size * scale, "tools/icon.png", "--out", file, stdout=subprocess.DEVNULL)
        run("iconutil", "-c", "icns", folder, "-o", to)


def build(version, identity):
    OUT.mkdir(parents=True, exist_ok=True)
    binary = program()
    app = OUT / f"{NAME}.app"
    shutil.rmtree(app, ignore_errors=True)
    contents, resources = app / "Contents", app / "Contents/Resources"
    (contents / "MacOS").mkdir(parents=True)
    shutil.copy(binary, contents / "MacOS/Leonie")
    for name in ASSETS:
        file = resources / "assets" / name
        file.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / "assets" / name, file)
    shutil.copyfile(ROOT / "LICENSE", resources / "LICENSE.txt")
    run(sys.executable, "tools/notices.py", resources / "Drittlizenzen.txt")
    (resources / "Credits.html").write_text(CREDITS)
    icon(resources / "Leonie.icns")
    info = {
        "CFBundleName": NAME,
        "CFBundleDisplayName": NAME,
        "CFBundleIdentifier": BUNDLE,
        "CFBundleExecutable": "Leonie",
        "CFBundleIconFile": "Leonie",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "CFBundleDevelopmentRegion": "de",
        "NSHumanReadableCopyright": "© 2026 Hendrik Reh",
        "LSMinimumSystemVersion": "13.0",
        "LSApplicationCategoryType": "public.app-category.kids-games",
        "LSArchitecturePriority": ["arm64"],
        "NSHighResolutionCapable": True,
    }
    with open(contents / "Info.plist", "wb") as file:
        plistlib.dump(info, file)
    hardened = ["--options", "runtime", "--timestamp"] if identity != "-" else []
    run("codesign", "--force", *hardened, "--sign", identity, app)
    check(app, version)
    return app


def check(app, version):
    """Compare the finished app with the list above and look into the program itself."""
    contents = app / "Contents"
    expected = {
        "Info.plist", "MacOS/Leonie", "_CodeSignature/CodeResources", "Resources/LICENSE.txt",
        "Resources/Drittlizenzen.txt", "Resources/Credits.html", "Resources/Leonie.icns",
    } | {f"Resources/assets/{name}" for name in ASSETS}
    found = {str(p.relative_to(contents)) for p in contents.rglob("*") if not p.is_dir()}
    found.discard("CodeResources")  # Apple's ticket after stapling
    if found != expected:
        raise SystemExit(f"Unexpected or missing files: {sorted(found ^ expected)}")
    for name in ASSETS:
        if (contents / "Resources/assets" / name).read_bytes() != (ROOT / "assets" / name).read_bytes():
            raise SystemExit(f"{name} differs from the project.")
    binary = contents / "MacOS/Leonie"
    data = binary.read_bytes()
    for secret in (b"/Users/", b"/Volumes/", b"LEONIE_HOME_TEST", b"LEONIE_CLIP"):
        if at := data.find(secret) + 1:
            raise SystemExit(f"The program contains {data[max(at - 40, 0):at + 60]!r}.")
    if output("lipo", "-archs", binary) != "arm64":
        raise SystemExit("Expected a program for Apple silicon only.")
    with open(contents / "Info.plist", "rb") as file:
        if plistlib.load(file)["CFBundleShortVersionString"] != version:
            raise SystemExit("The app has another version.")
    run("codesign", "--verify", "--deep", "--strict", app)


def notarize(app, version):
    profile = os.environ.get("NOTARY_PROFILE", "HendrikReh-Notary")
    archive = OUT / f"Leonie-und-Ina-{version}-macOS-arm64.zip"
    with tempfile.TemporaryDirectory(dir=OUT) as folder:
        upload = Path(folder) / "upload.zip"
        run("ditto", "-c", "-k", "--keepParent", app, upload)
        answer = json.loads(output("xcrun", "notarytool", "submit", upload, "--keychain-profile", profile,
                                   "--wait", "--timeout", "30m", "--output-format", "json"))
        if answer.get("status") != "Accepted":
            raise SystemExit(f"Apple did not accept the app: {answer}")
        run("xcrun", "stapler", "staple", app)
        archive.unlink(missing_ok=True)
        run("ditto", "-c", "-k", "--keepParent", app, archive)
        # What arrives on another Mac
        run("ditto", "-x", "-k", archive, folder)
        arrived = Path(folder) / app.name
        check(arrived, version)
        run("xcrun", "stapler", "validate", arrived)
        run("spctl", "--assess", "--type", "execute", "--verbose", arrived)
    return archive


def main():
    release = sys.argv[1:] == ["--release"]
    if sys.argv[1:] and not release:
        raise SystemExit(__doc__)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    if release:
        candidate(version)
    app = build(version, "Developer ID Application" if release else "-")
    print(f"{app.relative_to(ROOT)}: {output('du', '-sh', app).split()[0]}")
    if release:
        archive = notarize(app, version)
        print(f"{output('shasum', '-a', '256', archive)}\n{archive.stat().st_size / 1e6:.0f} MB")


if __name__ == "__main__":
    main()
