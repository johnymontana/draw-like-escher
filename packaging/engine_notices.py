#!/usr/bin/env python3
"""Notices for the Rust crates compiled into the prebuilt Relate engine (librelate_ffi).

The official @relate/relate-<platform> npm archive holds only the library and a package.json
whose licence field is "Apache-2.0". It ships no notice file. packaging/Relate-LICENSE.txt is
that Apache License 2.0 text and covers the engine's own crates. The third-party crates the
engine is built from are listed by the library itself: its build embedded the cargo-auditable
dependency list, a zlib-compressed JSON section named `.dep-v0`.

`--record` reads that list from an official archive and writes two files: the inventory
packaging/relate-engine-crates.json (crate sets per inventoried archive, and each crate's
licence) and the shipped notice packaging/Relate-engine-NOTICES.txt. Licence fields and texts
come from each crate's published source in the local Cargo registry, so recording needs those
sources but no network. The assembler reads the section again from the engine it installs and
stops when the library holds a crate that the inventory does not list.

    python3 packaging/engine_notices.py --record relate-relate-darwin-arm64-1.5.0.tgz --target darwin-arm64
    python3 packaging/engine_notices.py --check-library path/to/librelate_ffi.dylib
"""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import struct
import sys
import tarfile
import textwrap
import tomllib
import zlib

from notices import NoticeError, TARGETS, crate_line, crate_notice, render

HERE = Path(__file__).resolve().parent
INVENTORY = HERE / "relate-engine-crates.json"
NOTICE = HERE / "Relate-engine-NOTICES.txt"
ENGINE = "@relate/relate"
SECTION = b".dep-v0"


def audit_section(library: bytes) -> dict:
    """The decoded `.dep-v0` section of a 64-bit Mach-O or ELF library."""
    raw = None
    if library[:4] == b"\xcf\xfa\xed\xfe":  # Mach-O, 64-bit little-endian
        ncmds = struct.unpack_from("<I", library, 16)[0]
        offset = 32
        for _ in range(ncmds):
            cmd, size = struct.unpack_from("<II", library, offset)
            if cmd == 0x19:  # LC_SEGMENT_64
                nsects = struct.unpack_from("<I", library, offset + 64)[0]
                for i in range(nsects):
                    header = offset + 72 + 80 * i
                    if library[header:header + 16].rstrip(b"\0") == SECTION:
                        _, length, file_offset = struct.unpack_from("<QQI", library, header + 32)
                        raw = library[file_offset:file_offset + length]
            offset += size
    elif library[:6] == b"\x7fELF\x02\x01":  # ELF, 64-bit little-endian
        shoff = struct.unpack_from("<Q", library, 0x28)[0]
        shentsize, shnum, shstrndx = struct.unpack_from("<HHH", library, 0x3A)
        sections = [struct.unpack_from("<IIQQQQ", library, shoff + i * shentsize) for i in range(shnum)]
        names = sections[shstrndx][4]
        for name, _, _, _, file_offset, length in sections:
            if library[names + name:].split(b"\0", 1)[0] == SECTION:
                raw = library[file_offset:file_offset + length]
    else:
        raise NoticeError("The engine is not a 64-bit Mach-O or ELF library")
    if raw is None:
        raise NoticeError("The engine library carries no .dep-v0 dependency list")
    return json.loads(zlib.decompress(raw))


def compiled(audit: dict) -> tuple[list[str], list[str]]:
    """('name version' of the engine's own crates, of the crates.io crates) compiled into the
    library. Crates the list marks as build-only are left out."""
    own, third_party = set(), set()
    for package in audit["packages"]:
        if package.get("kind", "runtime") != "runtime":
            continue
        key = f"{package['name']} {package['version']}"
        source = package.get("source")
        if source == "local":
            own.add(key)
        elif source == "crates.io":
            third_party.add(key)
        else:
            raise NoticeError(f"{key} comes from {source!r}, which the notice cannot attribute")
    return sorted(own), sorted(third_party)


def library_from_archive(archive: Path, target: str) -> tuple[bytes, str]:
    """The engine library bytes and the archive's SHA-512 (base64, as npm records it)."""
    data = archive.read_bytes()
    digest = base64.b64encode(hashlib.sha512(data).digest()).decode()
    suffix = "dylib" if target.startswith("darwin-") else "so"
    with tarfile.open(archive, mode="r:gz") as package:
        with package.extractfile(f"package/lib/librelate_ffi.{suffix}") as library:
            return library.read(), digest


def check_library(library: bytes, inventory: dict | None = None) -> None:
    """Stop when the engine holds a crate the recorded notice does not cover."""
    inventory = inventory or json.loads(INVENTORY.read_text())
    own, third_party = compiled(audit_section(library))
    recorded_own = {c for t in inventory["targets"].values() for c in t["own"]}
    recorded = {c["crate"] for c in inventory["crates"]}
    missing = [c for c in own if c not in recorded_own] + [c for c in third_party if c not in recorded]
    if missing:
        raise NoticeError(
            "The Relate engine contains crates that packaging/Relate-engine-NOTICES.txt does not "
            "cover:\n  " + "\n  ".join(missing) + "\nRecord this engine with "
            "python3 packaging/engine_notices.py --record <archive> --target <target>")


def registry_package(key: str, substitute: str | None) -> tuple[dict, str | None]:
    """A crate's manifest fields from its published source in the local Cargo registry."""
    name, version = key.split(" ")
    registry = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry"
    folders = list(registry.glob(f"src/*/{name}-{version}/Cargo.toml"))
    found = version
    if not folders and substitute:
        found = substitute
        folders = list(registry.glob(f"src/*/{name}-{found}/Cargo.toml"))
    if not folders:
        raise NoticeError(f"{key}: its source is not in the local Cargo registry")
    manifest = Path(folders[0])
    with manifest.open("rb") as f:
        package = tomllib.load(f)["package"]
    checksum = None
    if found == version:
        crate = list(registry.glob(f"cache/*/{name}-{version}.crate"))
        if crate:
            checksum = hashlib.sha256(Path(crate[0]).read_bytes()).hexdigest()
    return ({"name": name, "version": version, "license": package.get("license"),
             "license_file": package.get("license-file"), "authors": package.get("authors"),
             "repository": package.get("repository"), "manifest_path": str(manifest),
             "checksum": checksum},
            f"{name} {found}" if found != version else None)


def header(inventory: dict) -> list[str]:
    own = sorted({c.split(" ")[0] for t in inventory["targets"].values() for c in t["own"]})
    archives = [f"{ENGINE}-{target} {inventory['engine_version']} (sha512-{t['sha512']})"
                for target, t in sorted(inventory["targets"].items())]
    return [
        f"Third-party software in the Relate engine (librelate_ffi, {ENGINE} {inventory['engine_version']})",
        "",
        f"The studio loads the prebuilt Relate engine from the official {ENGINE}-<platform> npm",
        "archive. That archive holds only the library and a package.json whose licence field is",
        "\"Apache-2.0\", with the repository https://github.com/relatedb/relate. It ships no notice",
        "file. Relate-LICENSE.txt, beside this file, is the Apache License 2.0 text. It covers the",
        *textwrap.wrap(f"engine's own {len(own)} crates: {', '.join(own)}.", 90, break_on_hyphens=False),
        "",
        f"The library is also built from the {len(inventory['crates'])} third-party Rust crates below. They are",
        "the crates that the dependency list embedded in the library (its cargo-auditable .dep-v0",
        "section) names as compiled in, read from these archives:",
        *[f"  {line}" for line in archives],
        "Each line gives the licence the crate declares and, where it offers a choice, the licence",
        "under which it is distributed here. The licence texts follow, each listed with the crates",
        "it covers. Source code for every crate is available from crates.io and from the",
        "repository named on its line. The engine also links the operating system's own libiconv",
        "and system frameworks, which are not distributed with the studio. The assembler read the",
        "same list from the engine in this package and checked that it names no crate missing here.",
    ]


def build(inventory: dict, substitutes: dict[str, str]) -> tuple[dict, str]:
    """The inventory with each crate's notice line, and the notice text, for the crates of
    every inventoried archive. A substitute, given now or recorded before, reads a crate's
    licence from another published version that is available offline."""
    recorded = {c["crate"]: c["substitute"] for c in inventory.get("crates", []) if c.get("substitute")}
    substitutes = {**recorded, **substitutes}
    keys = sorted({c for t in inventory["targets"].values() for c in t["crates"]})
    entries, crates, missing = [], [], []
    for key in keys:
        try:
            package, text_from = registry_package(key, substitutes.get(key))
            entry = {**crate_notice(package), "text_from": text_from}
        except NoticeError as error:
            missing.append(str(error))
            continue
        entries.append(entry)
        crates.append({"crate": key, "line": crate_line(entry),
                       **({"substitute": substitutes[key]} if text_from else {})})
    if missing:
        raise NoticeError("Engine crates without a licence notice:\n  " + "\n  ".join(missing))
    inventory = {**inventory, "crates": crates}
    return inventory, render(header(inventory), entries)


def record(archive: Path, target: str, substitutes: dict[str, str], engine_version: str) -> None:
    library, digest = library_from_archive(archive, target)
    from assemble import SHA512
    if digest != SHA512[target]:
        raise NoticeError(f"Expected the official {ENGINE}-{target}@{engine_version} archive")
    own, third_party = compiled(audit_section(library))
    inventory = json.loads(INVENTORY.read_text()) if INVENTORY.is_file() else {}
    if inventory.get("engine_version") != engine_version:
        inventory = {"engine_version": engine_version, "targets": {}, "crates": []}
    inventory["targets"][target] = {"sha512": digest, "own": own, "crates": third_party}
    inventory, text = build(inventory, substitutes)
    INVENTORY.write_text(json.dumps(inventory, indent=1) + "\n")
    NOTICE.write_text(text)
    print(f"{target}: {len(own)} engine crates, {len(third_party)} third-party crates; "
          f"{len(inventory['crates'])} in the notice")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--record", type=Path, help="official engine npm archive to inventory")
    parser.add_argument("--target", choices=sorted(TARGETS), help="the archive's platform")
    parser.add_argument("--substitute", action="append", default=[], metavar="NAME@VERSION=VERSION",
                        help="read a crate's licence from another published version found offline")
    parser.add_argument("--check-library", type=Path, help="check an engine library against the notice")
    args = parser.parse_args()
    try:
        if args.record:
            if not args.target:
                parser.error("--record needs --target")
            from assemble import ENGINE_VERSION
            substitutes = {}
            for item in args.substitute:
                crate, found = item.split("=", 1)
                substitutes[crate.replace("@", " ")] = found
            record(args.record, args.target, substitutes, ENGINE_VERSION)
        elif args.check_library:
            check_library(args.check_library.read_bytes())
            print("Every crate in the engine is covered by the notice")
        else:
            parser.error("give --record or --check-library")
    except NoticeError as error:
        sys.exit(str(error))


if __name__ == "__main__":
    main()
