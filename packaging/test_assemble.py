"""Checks for the assembler. Run: python3 -m unittest discover -s packaging"""
import contextlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import assemble  # noqa: E402


def tools(actool_succeeds: bool):
    """iconutil always succeeds; actool compiles Assets.car only when told to."""
    def run(command, **kwargs):
        if command[:2] == ["xcrun", "actool"] and actool_succeeds:
            folder = Path(command[command.index("--compile") + 1])
            (folder / "Assets.car").write_bytes(b"catalogue")
        code = 1 if command[:2] == ["xcrun", "actool"] and not actool_succeeds else 0
        return subprocess.CompletedProcess(command, code, "", "actool: no Icon Composer support")
    return run


class CoreRoutes(unittest.TestCase):
    def test_missing_project_practice_route_fails_assembly(self):
        import json
        from profiles import check_core_routes

        source = assemble.ROOT / "content/studio"
        catalog = {}
        for entry in json.loads((source / "pack.json").read_text())["lessons"]:
            lesson = json.loads((source / entry).read_text())
            catalog[lesson["id"]] = (entry, lesson)
        check_core_routes(catalog)
        catalog["maps-project"][1]["prerequisites"].remove("maps-contours")
        with self.assertRaisesRegex(ValueError, "maps-contours"):
            check_core_routes(catalog)


class DemoDistribution(unittest.TestCase):
    def test_linux_profiles_retain_all_stills_and_disable_playback(self):
        source = assemble.ROOT / "content/studio"
        for profile in ("pilot", "core", "studio"):
            with self.subTest(profile=profile), tempfile.TemporaryDirectory() as work:
                dest = Path(work) / "curriculum"
                assemble.install_curriculum(source, dest, profile)
                entries = json.loads((dest / "pack.json").read_text())["lessons"]
                assemble.limit_linux_playback(dest)
                count = 0
                for entry in entries:
                    lesson = json.loads((dest / entry).read_text())
                    original = json.loads((source / entry).read_text())
                    self.assertEqual(lesson["steps"], original["steps"])
                    for demo, authored in zip(lesson.get("demos", []), original.get("demos", []), strict=True):
                        self.assertEqual(demo, dict(authored, stills_only=True))
                        path = Path(entry).parent / demo["path"]
                        self.assertEqual((source / path).read_bytes(), (dest / path).read_bytes())
                        count += 1
                self.assertGreater(count, 0)


class MacIcon(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.resources = Path(self.tmp.name) / "Resources"
        self.resources.mkdir()
        self.work = Path(self.tmp.name) / "work"
        self.work.mkdir()

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_release_stops_when_the_icon_catalogue_cannot_be_built(self):
        with mock.patch.object(assemble.subprocess, "run", tools(actool_succeeds=False)):
            with self.assertRaisesRegex(assemble.IconError, "grey platter"):
                assemble.install_mac_icon(self.resources, self.work)
        self.assertFalse((self.resources / "Assets.car").exists())

    def test_a_development_package_only_warns(self):
        warning = io.StringIO()
        with mock.patch.object(assemble.subprocess, "run", tools(actool_succeeds=False)), \
                contextlib.redirect_stdout(warning):
            keys = assemble.install_mac_icon(self.resources, self.work, release=False)
        self.assertEqual(keys, {"CFBundleIconFile": "AppIcon"})
        self.assertIn("warning: Xcode's actool could not compile AppIcon.icon", warning.getvalue())

    def test_a_built_catalogue_names_the_icon_for_macos_26(self):
        with mock.patch.object(assemble.subprocess, "run", tools(actool_succeeds=True)):
            keys = assemble.install_mac_icon(self.resources, self.work)
        self.assertEqual(keys, {"CFBundleIconFile": "AppIcon", "CFBundleIconName": "AppIcon"})
        self.assertEqual((self.resources / "Assets.car").read_bytes(), b"catalogue")


if __name__ == "__main__":
    unittest.main()
