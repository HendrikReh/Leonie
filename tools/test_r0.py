"""Run with just test-reports. All capture fixtures are synthetic."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import r0


class ReportTests(unittest.TestCase):
    def test_nearest_rank_and_misses(self):
        row = r0.stats(list(range(100, 0, -1)))
        self.assertEqual(row, dict(n=100, median=50.5, p95=95, p99=99, over_16_67=84))
        self.assertEqual(r0.stats([16.67] * 60)["over_16_67"], 0)

    def test_reject_incomplete_or_invalid_samples(self):
        for bad in ([], [1] * 59, [1] * 60 + [0], [1] * 60 + [float("nan")]):
            with self.assertRaises(ValueError):
                r0.stats(bad)

    def test_missing_and_blank_frames(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            with self.assertRaises(ValueError):
                r0.verify_frames(directory, ["hug"])
            with patch.object(subprocess, "check_output", return_value="1280 800 0"):
                (directory / "hug.png").touch()
                with self.assertRaises(ValueError):
                    r0.verify_frames(directory, ["hug"])
            self.assertFalse((directory / "captures.json").exists())

    def test_low_contrast_preserves_evidence_and_flags_review(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            (directory / "fade.png").touch()
            with patch.object(subprocess, "check_output", return_value="1280 800 0.002"):
                r0.verify_frames(directory, ["fade"])
            rows = json.loads((directory / "captures.json").read_text())
            self.assertTrue(rows[0]["low_contrast"])

    def test_failed_route_is_visible_after_success(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            with patch.object(r0, "run", side_effect=[RuntimeError("test failure"), ""]), \
                    patch("builtins.print"), self.assertRaises(SystemExit):
                r0.capture(None, directory, ["mouse", "bau"])
            self.assertEqual((directory / "failures.json").read_text(), '["mouse"]')
            self.assertFalse((directory / "complete").exists())
