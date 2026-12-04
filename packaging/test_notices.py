"""Checks for the third-party notice generators. Run: python3 -m unittest discover -s packaging"""
import json
import os
from pathlib import Path
import re
import struct
import sys
import tempfile
import unittest
import zlib

sys.path.insert(0, str(Path(__file__).resolve().parent))
import assemble  # noqa: E402
import engine_notices  # noqa: E402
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

    def test_an_mpl_crate_carries_a_source_offer(self):
        pkg = synthetic_crate(self.folder, "MPL-2.0", {"LICENSE": "Mozilla Public License Version 2.0"})
        pkg.update(checksum="ab" * 32, repository="https://example.invalid/synthetic")
        text = notices.render(["header"], [notices.crate_notice(pkg)])
        self.assertIn("synthetic 1.0.0 is distributed under the Mozilla Public License 2.0", text)
        self.assertIn("https://crates.io/api/v1/crates/synthetic/1.0.0/download", text)
        self.assertIn(f"(SHA-256 {'ab' * 32})", text)


class LockedDependencies(unittest.TestCase):
    def test_every_compiled_crate_of_every_package_has_a_notice(self):
        cargo = os.environ.get("CARGO", "cargo")
        for target in sorted(notices.TARGETS):
            with self.subTest(target=target):
                text = notices.generate(target, cargo=cargo)
                self.assertIn(f"({target})", text.splitlines()[0])
                # MPL-2.0 section 3.2: each MPL crate, such as option-ext, says where its source is.
                mpl = re.findall(r"^(\S+) (\S+): .*\(used: [^)]*MPL-2\.0", text, re.M)
                self.assertIn("option-ext", [name for name, _ in mpl])
                for name, version in mpl:
                    self.assertIn(f"{name} {version} is distributed under the Mozilla Public License 2.0", text)
                    self.assertIn(f"https://crates.io/api/v1/crates/{name}/{version}/download", text)


def dep_list(packages):
    return zlib.compress(json.dumps({"format": 1, "packages": packages}).encode())


def synthetic_macho(section: bytes) -> bytes:
    """A 64-bit Mach-O with one segment holding the .dep-v0 section."""
    header = struct.pack("<IiiIIIII", 0xFEEDFACF, 0, 0, 6, 1, 152, 0, 0)
    offset = 32 + 152
    segment = struct.pack("<II16sQQQQiiII", 0x19, 152, b"__DATA", 0, 0, offset, len(section), 3, 3, 1, 0)
    sect = struct.pack("<16s16sQQIIIIIIII", b".dep-v0", b"__DATA", 0, len(section), offset, 0, 0, 0, 0, 0, 0, 0)
    return header + segment + sect + section


def synthetic_elf(section: bytes) -> bytes:
    """A 64-bit ELF with a null section, .dep-v0 and the section name table."""
    names = b"\0.dep-v0\0.shstrtab\0"
    data_at = 64
    names_at = data_at + len(section)
    shoff = names_at + len(names)
    header = b"\x7fELF\x02\x01\x01" + bytes(9) + struct.pack(
        "<HHIQQQIHHHHHH", 3, 0xB7, 1, 0, 0, shoff, 0, 64, 0, 0, 64, 3, 2)
    null = bytes(64)
    dep = struct.pack("<IIQQQQIIQQ", 1, 1, 0, 0, data_at, len(section), 0, 0, 1, 0)
    strtab = struct.pack("<IIQQQQIIQQ", 9, 3, 0, 0, names_at, len(names), 0, 0, 1, 0)
    return header + section + names + null + dep + strtab


ENGINE_PACKAGES = [
    {"name": "engine-core", "version": "1.0.0", "source": "local", "root": True},
    {"name": "permissive", "version": "2.0.0", "source": "crates.io"},
    {"name": "generator", "version": "3.0.0", "source": "crates.io", "kind": "build"},
]


class EngineNotice(unittest.TestCase):
    def test_the_dependency_list_is_read_from_mach_o_and_elf(self):
        for build in (synthetic_macho, synthetic_elf):
            with self.subTest(format=build.__name__):
                audit = engine_notices.audit_section(build(dep_list(ENGINE_PACKAGES)))
                own, third_party = engine_notices.compiled(audit)
                # Build-only crates do not ship in the library.
                self.assertEqual((own, third_party), (["engine-core 1.0.0"], ["permissive 2.0.0"]))

    def test_a_library_without_a_dependency_list_fails(self):
        with self.assertRaisesRegex(notices.NoticeError, "no .dep-v0"):
            engine_notices.audit_section(synthetic_elf(b"").replace(b".dep-v0", b".rodata"))

    def test_a_crate_from_an_unknown_source_fails(self):
        packages = ENGINE_PACKAGES + [{"name": "forked", "version": "0.1.0", "source": "git"}]
        with self.assertRaisesRegex(notices.NoticeError, "forked 0.1.0"):
            engine_notices.compiled(engine_notices.audit_section(synthetic_macho(dep_list(packages))))

    def test_an_engine_crate_missing_from_the_notice_stops_the_package(self):
        inventory = {"targets": {"darwin-arm64": {"own": ["engine-core 1.0.0"], "crates": []}},
                     "crates": [{"crate": "permissive 2.0.0"}]}
        library = synthetic_macho(dep_list(ENGINE_PACKAGES + [
            {"name": "unrecorded", "version": "0.3.0", "source": "crates.io"}]))
        with self.assertRaisesRegex(notices.NoticeError, "unrecorded 0.3.0"):
            engine_notices.check_library(library, inventory)
        engine_notices.check_library(synthetic_macho(dep_list(ENGINE_PACKAGES)), inventory)

    def test_the_shipped_engine_notice_matches_its_inventory(self):
        inventory = json.loads(engine_notices.INVENTORY.read_text())
        text = engine_notices.NOTICE.read_text()
        self.assertEqual(inventory["engine_version"], assemble.ENGINE_VERSION)
        self.assertTrue(inventory["targets"], "no engine archive is inventoried")
        for target, recorded in inventory["targets"].items():
            # A new engine release must be inventoried again before it can be packaged.
            self.assertEqual(recorded["sha512"], assemble.SHA512[target], target)
            self.assertIn(f"{engine_notices.ENGINE}-{target} {assemble.ENGINE_VERSION} (sha512-{recorded['sha512']})", text)
        named = sorted({c for t in inventory["targets"].values() for c in t["crates"]})
        # The header names the inventoried archives and the engine's own crates.
        self.assertEqual([c["crate"] for c in inventory["crates"]], named)
        self.assertTrue(text.startswith("\n".join(engine_notices.header(inventory)) + "\n"))
        covered = {crate for line in re.findall(r"^Covers: (.*)$", text, re.M) for crate in line.split(", ")}
        for crate in inventory["crates"]:
            with self.subTest(crate=crate["crate"]):
                self.assertIn("\n" + crate["line"] + "\n", text)
                self.assertIn(crate["crate"], covered)
                used = re.search(r"\(used: ([^)]*)\)", crate["line"]).group(1).split(" AND ")
                self.assertTrue(set(used) <= notices.ACCEPTED, used)

    def test_the_inventoried_archives_regenerate_the_shipped_notice(self):
        """Where the official archives and the crates' published sources are on this machine,
        the engine's own dependency list gives exactly the shipped inventory and notice."""
        folder = Path(os.environ.get("DLE_ENGINE_ARCHIVES", assemble.ROOT / ".studio-state/engine-packages"))
        inventory = json.loads(engine_notices.INVENTORY.read_text())
        found = False
        for target, recorded in inventory["targets"].items():
            archive = folder / f"relate-relate-{target}-{inventory['engine_version']}.tgz"
            if not archive.is_file():
                continue
            found = True
            library, digest = engine_notices.library_from_archive(archive, target)
            self.assertEqual(digest, recorded["sha512"])
            own, third_party = engine_notices.compiled(engine_notices.audit_section(library))
            self.assertEqual((own, third_party), (recorded["own"], recorded["crates"]), target)
            engine_notices.check_library(library, inventory)
        if not found:
            self.skipTest(f"no inventoried engine archive in {folder}")
        try:
            rebuilt, text = engine_notices.build(inventory, {})
        except notices.NoticeError as error:
            self.skipTest(f"engine crate sources are not all available offline: {error}")
        self.assertEqual(rebuilt, inventory)
        self.assertEqual(text, engine_notices.NOTICE.read_text())


if __name__ == "__main__":
    unittest.main()
