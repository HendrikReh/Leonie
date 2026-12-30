"""Run just test-profiles. All CLI operations use a fresh fake home."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
PLAY = ROOT / "target/playtest/release/leonie"
GAME = ROOT / "target/interactive/release/leonie"


class ProfileCommands(unittest.TestCase):
    def test_import_administration_and_export(self):
        with tempfile.TemporaryDirectory(dir=ROOT / "target/playtest") as home:
            folder = Path(home) / "fixture"
            folder.mkdir()
            env = {k: v for k, v in os.environ.items() if not k.startswith("LEONIE_")}
            env.update(HOME=home, LEONIE_DATA_DIR=str(folder), BEVY_ASSET_ROOT=str(ROOT))
            original = (ROOT / "tests/fixtures/v1/combined.json").read_bytes()
            legacy = folder / "settings.json"
            legacy.write_bytes(original)

            def command(text, action="--profile"):
                return subprocess.run([GAME, action], cwd=ROOT, timeout=60, check=True,
                                      env=env, input=text, capture_output=True, text=True).stdout

            subprocess.run([PLAY], env=dict(env, LEONIE_OFFSCREEN="1", LEONIE_TITLE_TEST="1"),
                           check=True, timeout=600, cwd=ROOT, capture_output=True)
            root = folder / "Profiles-v2"
            primary = root / "p01/current.json"
            other = root / "p02/current.json"
            untouched = other.read_bytes()
            before = primary.read_bytes()
            data = json.loads(before)["data"]
            self.assertTrue(data["Player"]["island"]["bear"])
            self.assertIn("Abgebrochen", command("1\nL\n\n"))
            self.assertEqual(primary.read_bytes(), before)
            self.assertIn("Profil geändert", command("1\nL\nERWACHSEN LÖSCHEN Leonie\n"))
            self.assertEqual(json.loads(primary.read_bytes())["data"]["Player"]["checkpoint"], "Bedroom")
            primary.write_bytes(b"damaged")
            self.assertIn("Profil geändert", command("1\nA\n1\nERWACHSEN ZURÜCKHOLEN Leonie\n"))
            self.assertEqual(json.loads(primary.read_bytes())["data"], data)
            self.assertEqual(next(root.glob("quarantine-p01-*/current.json")).read_bytes(), b"damaged")
            self.assertEqual(untouched, other.read_bytes())
            self.assertEqual(legacy.read_bytes(), original)
            export = folder / "Diagnose.txt"
            command("\n", "--diagnose")
            self.assertFalse(export.exists())
            command("ERWACHSEN EXPORT\n", "--diagnose")
            self.assertEqual(export.read_text().splitlines(), [
                "Leonie – Speicherdiagnose V2", "start 1", "protected 0",
                "write_failed 0", "retry_ok 0",
            ])
            self.assertFalse((Path(home) / "Library/Application Support/Leonie").exists())


if __name__ == "__main__":
    unittest.main()
