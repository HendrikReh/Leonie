"""Run via just test-paths. Never pass the developer's home to the child."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
PLAY = ROOT / "target/playtest"
EXE = PLAY / "release/leonie"


class PathSafety(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(dir=PLAY)
        self.addCleanup(scratch.cleanup)
        self.home = Path(scratch.name)
        self.family = self.home / "Library/Application Support/Leonie/Prototype-0.1"
        self.family.mkdir(parents=True)
        self.marker = self.family / "settings.json"
        self.original = (ROOT / "tests/fixtures/v1/combined.json").read_bytes()
        self.marker.write_bytes(self.original)
        self.entries = set(self.family.rglob("*"))
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("LEONIE_")}
        self.env.update(HOME=str(self.home), BEVY_ASSET_ROOT=str(ROOT),
                        LEONIE_OFFSCREEN="1", LEONIE_TITLE_TEST="1")

    def untouched(self):
        self.assertEqual(self.original, self.marker.read_bytes())
        self.assertEqual(set(self.family.rglob("*")), self.entries)

    def test_refused_before_launch(self):
        link = self.home / "alias"
        link.symlink_to(self.family, target_is_directory=True)
        other = self.home / "other"
        other.mkdir()
        (other / "settings.json").symlink_to(self.marker)
        nested = self.family / "nested"
        nested.mkdir()
        self.entries = set(self.family.rglob("*"))
        hard = self.home / "hard"
        hard.mkdir()
        os.link(self.marker, hard / "settings.json")
        for directory in (self.family, "", self.family / ".." / self.family.name,
                          self.family / "nested", self.family.parent, link,
                          link / "child", other, hard, PLAY, ROOT):
            with self.subTest(path=directory):
                result = subprocess.run([EXE], cwd=ROOT, timeout=8, capture_output=True,
                                        env=dict(self.env, LEONIE_DATA_DIR=str(directory)))
                self.assertEqual(result.returncode, 2, result.stderr[-300:])
                self.assertIn(b"Testordner", result.stderr)
                self.untouched()

    def test_capture_names_cannot_escape(self):
        output = self.home / "captures"
        output.mkdir()
        for key in ("LEONIE_VIEWS", "LEONIE_RUNDEN_TEST"):
            result = subprocess.run([EXE], cwd=ROOT, timeout=8, capture_output=True,
                                    env=dict(self.env, LEONIE_DATA_DIR=str(output),
                                             **{key: "../escape"}))
            self.assertEqual(result.returncode, 2)
            self.untouched()

    def test_missing_uses_fresh_profile(self):
        result = subprocess.run([EXE], cwd=ROOT, env=self.env, check=True,
                                capture_output=True, text=True, timeout=600)
        path = next(s.removeprefix("Testordner: ") for s in result.stdout.splitlines()
                    if s.startswith("Testordner: "))
        self.assertEqual(Path(path).parent, PLAY.resolve())
        self.assertTrue(Path(path).is_dir())
        self.untouched()


if __name__ == "__main__":
    unittest.main()
