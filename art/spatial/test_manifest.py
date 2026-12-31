import copy
import unittest

import manifest


class Contracts(unittest.TestCase):
    def setUp(self):
        self.data = manifest.generate(
            "playground", manifest.ROOT / "assets/spielplatz/Spielplatz.glb"
        )

    def test_bad_contracts_are_rejected(self):
        for mutate in [
            lambda m: m.update(schema=0),
            lambda m: m["camera"].pop("swing"),
            lambda m: m["proxies"].append(m["proxies"][0]),
            lambda m: m["bindings"].update(frame="unknown"),
            lambda m: m["dimensions"].update(ROPE=5),
        ]:
            data = copy.deepcopy(self.data)
            mutate(data)
            with self.assertRaises(ValueError):
                manifest.validate(data)

    def test_duplicate_keys_are_not_overwritten(self):
        with self.assertRaises(ValueError):
            manifest.unique([("tower", 1), ("tower", 2)])

    def test_reproducible(self):
        for key, (asset, _) in manifest.SOURCES.items():
            first = manifest.generate(key, manifest.ROOT / "assets" / asset)
            second = manifest.generate(key, manifest.ROOT / "assets" / asset)
            self.assertEqual(manifest.encode(first), manifest.encode(second))

    def test_runtime_ids(self):
        for key in ("bedroom", "home"):
            m = manifest.generate(key, manifest.ROOT / "assets" / manifest.SOURCES[key][0])
            first, second = list(m["model"]["nodes"].values())[:2]
            for bad in [None, "unknown", second["game_id"]]:
                first["game_id"] = bad
                with self.assertRaises(ValueError):
                    manifest.validate(m)

    def test_duplicate_authored_keys(self):
        from unittest.mock import patch

        with (
            patch("pathlib.Path.read_text", return_value='{"solids":{"tree":1,"tree":2}}'),
            self.assertRaises(ValueError),
        ):
            manifest.locations.load("garden")
