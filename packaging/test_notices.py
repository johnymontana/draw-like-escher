"""Checks for the third-party notice generator. Run: python3 -m unittest discover -s packaging"""
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import notices  # noqa: E402

MIT_TEXT = "Permission is hereby granted, free of charge, to any person obtaining a copy"


def synthetic_crate(folder: Path, license=None, files=None, license_file=None):
    (folder / "Cargo.toml").write_text("[package]\nname = \"synthetic\"\n")
    for name, text in (files or {}).items():
        (folder / name).write_text(text)
    return {"name": "synthetic", "version": "1.0.0", "license": license, "license_file": license_file,
            "authors": ["A. Person <a@example.invalid>"], "manifest_path": str(folder / "Cargo.toml")}


class NoticeRules(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.folder = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_crate_without_a_licence_fails(self):
        with self.assertRaisesRegex(notices.NoticeError, "declares no licence"):
            notices.crate_notice(synthetic_crate(self.folder))

    def test_a_licence_with_no_text_fails(self):
        # No standard BSD-2-Clause text is kept, so a crate that ships none has no notice.
        with self.assertRaisesRegex(notices.NoticeError, "no accepted licence"):
            notices.crate_notice(synthetic_crate(self.folder, "BSD-2-Clause"))

    def test_an_unaccepted_licence_fails(self):
        with self.assertRaisesRegex(notices.NoticeError, "no accepted licence"):
            notices.crate_notice(synthetic_crate(self.folder, "GPL-3.0-only"))

    def test_a_choice_skips_copyleft_and_prefers_shipped_texts(self):
        entry = notices.crate_notice(synthetic_crate(
            self.folder, "GPL-2.0-only OR Apache-2.0 OR MIT", {"LICENSE-MIT": MIT_TEXT}))
        self.assertEqual(entry["used"], ["MIT"])
        self.assertIn(MIT_TEXT, entry["texts"][0][1])

    def test_a_missing_text_falls_back_to_the_standard_one_with_the_authors(self):
        entry = notices.crate_notice(synthetic_crate(self.folder, "MIT/Apache-2.0"))
        self.assertEqual(entry["used"], ["MIT"])
        self.assertIn("Copyright (c) A. Person", entry["texts"][0][1])

    def test_every_part_of_a_conjunction_is_kept(self):
        entry = notices.crate_notice(synthetic_crate(self.folder, "(MIT OR Apache-2.0) AND Zlib"))
        self.assertEqual(entry["used"], ["MIT", "Zlib"])

    def test_spdx_expressions(self):
        self.assertEqual(notices.parse_spdx("Apache-2.0 WITH LLVM-exception OR MIT"),
                         ("or", ["Apache-2.0 WITH LLVM-exception", "MIT"]))
        with self.assertRaises(notices.NoticeError):
            notices.parse_spdx("(MIT OR")


class LockedDependencies(unittest.TestCase):
    def test_every_compiled_crate_of_every_package_has_a_notice(self):
        cargo = os.environ.get("CARGO", "cargo")
        for target in sorted(notices.TARGETS):
            with self.subTest(target=target):
                text = notices.generate(target, cargo=cargo)
                self.assertIn(f"({target})", text.splitlines()[0])


if __name__ == "__main__":
    unittest.main()
