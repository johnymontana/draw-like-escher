#!/usr/bin/env python3
"""Write the third-party notice file for the Rust crates compiled into a packaged binary.

The crate set is the locked, offline `cargo tree` of the binary for one target, following
normal dependencies (build scripts and dev-dependencies are not shipped). Licence fields come
from `cargo metadata`. Each crate's licence text is the file the crate ships for the licence
used, or the standard text in packaging/license-texts when the crate ships none. Generation
fails when a crate declares no licence, uses a licence outside ACCEPTED, or has no text.

    python3 packaging/notices.py --target linux-x64 --output NOTICES.txt
    python3 packaging/notices.py --check            # every packaged target, no output
"""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
TEXTS = Path(__file__).resolve().parent / "license-texts"
# Package target name (as in assemble.py) -> Rust target triple.
TARGETS = {
    "darwin-arm64": "aarch64-apple-darwin",
    "darwin-x64": "x86_64-apple-darwin",
    "linux-x64": "x86_64-unknown-linux-gnu",
    "linux-arm64": "aarch64-unknown-linux-gnu",
}
# Licences the package may ship under. A choice (OR) skips anything else, such as GPL-2.0-only.
ACCEPTED = {
    "0BSD", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause",
    "BSL-1.0", "CC0-1.0", "ISC", "MIT", "MPL-2.0", "Unicode-3.0", "Unicode-DFS-2016",
    "Unlicense", "Zlib",
}
LICENSE_FILE = re.compile(r"^(LICEN[CS]E|COPYING|UNLICENSE)", re.I)
NOTICE_FILE = re.compile(r"^(NOTICE|COPYRIGHT|AUTHORS)", re.I)


class NoticeError(ValueError):
    pass


def classify(text: str) -> set[str]:
    """Recognise the licences a shipped file contains by their wording."""
    t = " ".join(text.split())
    found = set()
    if "LLVM Exceptions to the Apache 2.0 License" in t:
        found.add("Apache-2.0 WITH LLVM-exception")
    if "Apache License" in t and "Version 2.0" in t:
        found.add("Apache-2.0")
    if "Mozilla Public License Version 2.0" in t or "Mozilla Public License, version 2.0" in t:
        found.add("MPL-2.0")
    if "GNU GENERAL PUBLIC LICENSE" in t.upper() and "Version 2" in t:
        found.add("GPL-2.0-only")
    if "Boost Software License" in t:
        found.add("BSL-1.0")
    if "UNICODE LICENSE V3" in t.upper():
        found.add("Unicode-3.0")
    if "UNICODE, INC. LICENSE AGREEMENT" in t.upper():
        found.add("Unicode-DFS-2016")
    if "This is free and unencumbered software released into the public domain" in t:
        found.add("Unlicense")
    if "CC0" in t or "Creative Commons Legal Code" in t:
        found.add("CC0-1.0")
    if "Permission is hereby granted, free of charge" in t:
        found.add("MIT")
    if "This software is provided 'as-is'" in t or 'This software is provided "as-is"' in t:
        found.add("Zlib")
    if "Redistribution and use in source and binary forms" in t:
        found.add("BSD-3-Clause" if "Neither the name" in t or "names of its contributors" in t else "BSD-2-Clause")
    if "Permission to use, copy, modify, and/or distribute this software" in t or \
            "Permission to use, copy, modify, and distribute this software" in t:
        found.add("ISC" if "provided that the above copyright notice" in t else "0BSD")
    return found


def parse_spdx(expression: str):
    """Parse an SPDX expression (with the old '/' separator) into nested ('or'|'and', [...]) / id."""
    tokens = re.findall(r"\(|\)|[^\s()/]+|/", expression.replace("/", " / "))
    tokens = ["OR" if tok == "/" else tok for tok in tokens]
    pos = 0

    def peek():
        return tokens[pos] if pos < len(tokens) else None

    def take():
        nonlocal pos
        pos += 1
        return tokens[pos - 1] if pos <= len(tokens) else None

    def factor():
        tok = take()
        if tok == "(":
            node = expr()
            if take() != ")":
                raise NoticeError(f"Unbalanced licence expression {expression!r}")
            return node
        if tok in (None, ")", "OR", "AND", "WITH"):
            raise NoticeError(f"Malformed licence expression {expression!r}")
        if peek() == "WITH":
            take()
            return f"{tok} WITH {take()}"
        return tok

    def term():
        parts = [factor()]
        while peek() == "AND":
            take()
            parts.append(factor())
        return parts[0] if len(parts) == 1 else ("and", parts)

    def expr():
        parts = [term()]
        while peek() == "OR":
            take()
            parts.append(term())
        return parts[0] if len(parts) == 1 else ("or", parts)

    node = expr()
    if pos != len(tokens):
        raise NoticeError(f"Malformed licence expression {expression!r}")
    return node


def choose(node, shipped: set[str]):
    """Licence ids to comply with: every AND part, and the first accepted OR alternative,
    preferring one whose texts the crate ships. None when nothing acceptable has a text."""
    if isinstance(node, str):
        if node not in ACCEPTED:
            return None
        if node in shipped or standard_text_path(node).is_file():
            return [node]
        return None
    kind, parts = node
    if kind == "and":
        chosen = []
        for part in parts:
            ids = choose(part, shipped)
            if ids is None:
                return None
            chosen += ids
        return chosen
    options = [ids for ids in (choose(part, shipped) for part in parts) if ids is not None]
    if not options:
        return None
    return next((ids for ids in options if all(i in shipped for i in ids)), options[0])


def standard_text_path(spdx: str) -> Path:
    return TEXTS / f"{spdx.replace(' ', '_')}.txt"


def compiled_crates(target: str, package: str, cargo: str) -> list[tuple[str, str]]:
    """(name, version) of every registry crate compiled into `package` for `target`."""
    # --color never: CARGO_TERM_COLOR=always (as in CI) would wrap the " (*)" marker in escapes.
    result = subprocess.run(
        [cargo, "tree", "--locked", "--offline", "--color", "never", "-p", package, "-e", "normal",
         "--target", TARGETS[target], "--prefix", "none", "--format", "{p}"],
        cwd=ROOT, text=True, stdout=subprocess.PIPE, check=True)
    crates = set()
    for line in result.stdout.splitlines():
        line = line.removesuffix(" (*)").strip()
        if not line or line.endswith(")"):
            continue  # workspace members print their path; they are this project's own code
        name, version = line.split(" v", 1)
        crates.add((name, version))
    return sorted(crates)


def metadata(cargo: str) -> dict:
    result = subprocess.run(
        # The target-specific tree can include proc macros built for the host. Their
        # transitive sources may be absent from target-filtered metadata.
        [cargo, "metadata", "--locked", "--offline", "--format-version", "1"],
        cwd=ROOT, text=True, stdout=subprocess.PIPE, check=True)
    with (ROOT / "Cargo.lock").open("rb") as f:
        checksums = {(p["name"], p["version"]): p.get("checksum") for p in tomllib.load(f)["package"]}
    return {(p["name"], p["version"]): {**p, "checksum": checksums.get((p["name"], p["version"]))}
            for p in json.loads(result.stdout)["packages"] if p["source"] is not None}


def crate_notice(pkg: dict) -> dict:
    """The licence ids used for one crate and the texts that cover them."""
    name = f"{pkg['name']} {pkg['version']}"
    folder = Path(pkg["manifest_path"]).parent
    files = sorted(f for f in os.listdir(folder) if (folder / f).is_file())
    shipped, notices = {}, []
    for f in files:
        if LICENSE_FILE.match(f):
            text = (folder / f).read_text(errors="replace")
            for kind in classify(text):
                shipped.setdefault(kind, (f, text))
        elif NOTICE_FILE.match(f):
            notices.append((f, (folder / f).read_text(errors="replace")))
    expression = pkg.get("license")
    if not expression and pkg.get("license_file"):
        path = folder / pkg["license_file"]
        if not path.is_file():
            raise NoticeError(f"{name}: its licence file {pkg['license_file']} is missing")
        return {"crate": pkg, "expression": f"see {pkg['license_file']}", "used": ["custom"],
                "texts": [(f"{pkg['license_file']} from {name}", path.read_text(errors="replace"))] + notices}
    if not expression:
        raise NoticeError(f"{name} declares no licence")
    used = choose(parse_spdx(expression), set(shipped))
    if used is None:
        raise NoticeError(f"{name}: no accepted licence with a text in {expression!r}")
    texts = []
    for spdx in used:
        if spdx in shipped:
            file, text = shipped[spdx]
            texts.append((spdx, text))
        else:
            text = standard_text_path(spdx).read_text()
            if spdx in ("MIT", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib"):
                holders = ", ".join(a.split(" <")[0] for a in pkg.get("authors") or []) or f"the {pkg['name']} authors"
                text = text.replace("<copyright holders>", holders)
            texts.append((spdx, text))
    return {"crate": pkg, "expression": expression, "used": used,
            "texts": texts + [(f"{file} from {name}", text) for file, text in notices]}


def generate(target: str, package: str = "drawing-studio", cargo: str = "cargo") -> str:
    meta = metadata(cargo)
    entries, missing = [], []
    for key in compiled_crates(target, package, cargo):
        if key not in meta:
            missing.append(f"{key[0]} {key[1]} is not in cargo metadata")
            continue
        try:
            entries.append(crate_notice(meta[key]))
        except NoticeError as error:
            missing.append(str(error))
    if missing:
        raise NoticeError("Crates without a recorded licence notice:\n  " + "\n  ".join(missing))
    return render([
        f"Third-party software in {package} ({target})",
        "",
        f"{package} is built from the {len(entries)} Rust crates below, at the versions locked in",
        "Cargo.lock. Each line gives the licence the crate declares and, where it offers a choice,",
        "the licence under which it is distributed here. The licence texts follow, each listed",
        "with the crates it covers. Source code for every crate is available from crates.io and",
        "from the repository named on its line.",
    ], entries)


def crate_line(entry: dict) -> str:
    crate = entry["crate"]
    source = crate.get("repository") or f"https://crates.io/crates/{crate['name']}"
    line = (f"{crate['name']} {crate['version']}: {entry['expression']}"
            f" (used: {' AND '.join(entry['used'])}) {source}")
    if entry.get("text_from"):
        line += f" [licence and text read from {entry['text_from']}, the version available offline]"
    return line


def source_offers(entries: list[dict]) -> list[str]:
    """MPL-2.0 section 3.2: tell recipients of the executable how to obtain each covered
    crate's Source Code Form. The crates are compiled unmodified from crates.io."""
    lines = []
    for entry in entries:
        if "MPL-2.0" not in entry["used"]:
            continue
        crate = entry["crate"]
        name, version = crate["name"], crate["version"]
        where = f"https://crates.io/api/v1/crates/{name}/{version}/download"
        lines += ["", f"{name} {version} is distributed under the Mozilla Public License 2.0, in executable",
                  "form and without modification. Its complete Source Code Form is available at no",
                  f"charge as the published crate {where}"]
        if crate.get("checksum"):
            lines.append(f"(SHA-256 {crate['checksum']})")
        if crate.get("repository"):
            lines.append(f"and from its repository {crate['repository']}")
        lines[-1] += "."
    if lines:
        lines = ["", "=" * 78, "Source code of MPL-2.0 software", "=" * 78] + lines
    return lines


def render(header: list[str], entries: list[dict]) -> str:
    """The header, one line per crate, any MPL-2.0 source offers, then each distinct licence
    text once, listing every crate it covers."""
    groups: dict[str, tuple[str, str, list[str]]] = {}
    for entry in entries:
        crate = f"{entry['crate']['name']} {entry['crate']['version']}"
        for title, text in entry["texts"]:
            covered = groups.setdefault(" ".join(text.split()), (title, text, []))[2]
            if crate not in covered:
                covered.append(crate)
    lines = header + [""] + [crate_line(entry) for entry in entries] + source_offers(entries)
    for title, text, crates in groups.values():
        lines += ["", "=" * 78, title, "Covers: " + ", ".join(crates), "=" * 78, "", text.rstrip()]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--target", choices=sorted(TARGETS), help="package target (default: every target with --check)")
    parser.add_argument("--output", type=Path, help="notice file to write")
    parser.add_argument("--check", action="store_true", help="only verify that every crate has a notice")
    args = parser.parse_args()
    cargo = os.environ.get("CARGO", "cargo")
    targets = [args.target] if args.target else sorted(TARGETS) if args.check else None
    if not targets:
        parser.error("--target is required unless --check is given")
    try:
        for target in targets:
            text = generate(target, cargo=cargo)
            count = text.split(" Rust crates below", 1)[0].rsplit(" ", 1)[-1]
            print(f"{target}: {count} crates, each with a licence notice")
            if args.output:
                args.output.write_text(text)
    except NoticeError as error:
        sys.exit(str(error))


if __name__ == "__main__":
    main()
