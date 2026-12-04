#!/usr/bin/env python3
"""Assemble a relocatable Drawing Studio install from a native build and an official engine."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

from notices import generate as third_party_notices
from profiles import install_curriculum

ROOT = Path(__file__).resolve().parents[1]
ENGINE_VERSION = "1.5.0"
# dist.integrity from the four @relate/relate-<platform> package manifests on npm.
SHA512 = {
    "linux-x64": "0hlRwt+Kd8WB5dnb6s3/Mx1FUbBK9ekmCgijWy9tS3UTK34x2ir/CBpGWtlGW6whsOOMR7jRu3+Q9B+svk6X+A==",
    "linux-arm64": "FGcFFFnE2KxXgvUcLvs9JaUBHneq+Ls+FFb8sNeZEeHsUUI/W76aGR4PuCXXxVsvmZfr2sS4Ay4IWCGTchaCAw==",
    "darwin-x64": "YIn5WmsGZ1kMV5W0O8mS4dvTr5rr4x4ISTZNheCTKNAKU9AF7qQnvY82uV+yMCT+t/mA+Lz+YG6AW0fRpGBBFQ==",
    "darwin-arm64": "wgnzgz8N3h1J4HdPLjIDByMS9Y2kvbZ37j/KyVi1WtxbbcGjr9rVaevBUrE1+E4x6jc/hxaPPDnh3caBi9mekw==",
}
DESKTOP = """[Desktop Entry]
Type=Application
Name=Drawing Studio
Comment=Practice pencil drawing in a paper sketchbook
Exec=drawing-studio
Icon=applications-graphics
Terminal=false
Categories=Education;Art;
"""


def host_target():
    system = platform.system().lower()
    arch = {"x86_64": "x64", "amd64": "x64", "aarch64": "arm64", "arm64": "arm64"}.get(platform.machine().lower())
    target = f"{system}-{arch}"
    if target not in SHA512:
        raise ValueError(f"No supported native package for {target}")
    return target


def release_binary():
    # Cargo reports the real artifact even when CARGO_TARGET_DIR is overridden.
    result = subprocess.run(["cargo", "build", "--offline", "--locked", "--release", "-p",
                             "drawing-studio", "--message-format=json-render-diagnostics"],
                            cwd=ROOT, text=True, stdout=subprocess.PIPE, check=True)
    for line in result.stdout.splitlines():
        event = json.loads(line)
        if event.get("reason") == "compiler-artifact" and event.get("executable") and event["target"]["name"] == "drawing-studio":
            return Path(event["executable"])
    raise ValueError("Cargo did not report the studio executable")


def install_engine(archive, target, dest):
    with archive.open("rb") as source:
        digest = hashlib.file_digest(source, "sha512").digest()
        if digest != base64.b64decode(SHA512[target]):
            raise ValueError(f"Expected the official @relate/relate-{target}@{ENGINE_VERSION} archive")
        source.seek(0)
        with tarfile.open(fileobj=source, mode="r:gz") as package:
            entry = package.getmember(f"package/lib/{dest.name}")
            if not entry.isfile():
                raise ValueError("The engine entry must be a regular file")
            with package.extractfile(entry) as engine, dest.open("xb") as output:
                shutil.copyfileobj(engine, output)
    dest.chmod(0o755)


def assemble(args):
    target = host_target()
    mac = target.startswith("darwin-")
    output = args.output.absolute()
    if output.exists() or output.is_symlink():
        raise ValueError(f"Choose a new output directory: {output}")
    if mac and output.suffix != ".app":
        raise ValueError("The macOS output must end in .app")
    binary = args.binary or release_binary()
    if not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError(f"Missing native drawing-studio executable: {binary}")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".drawing-package-", dir=output.parent) as work:
        bundle = Path(work) / output.name
        if mac:
            contents = bundle / "Contents"
            binaries = contents / "MacOS"
            resources = contents / "Resources"
            native = contents / "Frameworks/librelate_ffi.dylib"
        else:
            binaries = bundle / "bin"
            resources = bundle / "share/draw-like-escher"
            native = binaries / "librelate_ffi.so"
        binaries.mkdir(parents=True)
        resources.mkdir(parents=True)
        native.parent.mkdir(parents=True, exist_ok=True)
        install_engine(args.engine, target, native)
        shutil.copy2(binary, binaries / "drawing-studio")
        install_curriculum(ROOT / "content/studio", resources / "curriculum", args.curriculum)
        notices = resources / "licenses"
        notices.mkdir()
        shutil.copy2(ROOT / "packaging/Relate-LICENSE.txt", notices)
        shutil.copy2(ROOT / "crates/studio/assets/Liberation-OFL.txt", notices)
        # gpui-component compiles a few Lucide icons, such as the field chevron, into the studio.
        shutil.copy2(ROOT / "packaging/Lucide-LICENSE.txt", notices)
        # Every Rust crate compiled into the executable, from the locked set for this target.
        # Raises, and so stops the package, when a crate has no recorded licence text.
        (notices / "THIRD-PARTY-NOTICES.txt").write_text(third_party_notices(target))
        if mac:
            with (ROOT / "crates/studio/Cargo.toml").open("rb") as f:
                version = tomllib.load(f)["package"]["version"]
            with (contents / "Info.plist").open("wb") as f:
                plistlib.dump({
                    "CFBundleIdentifier": "org.drawlikeescher.DrawingStudio",
                    "CFBundleName": "Drawing Studio",
                    "CFBundleExecutable": "drawing-studio",
                    "CFBundlePackageType": "APPL",
                    "CFBundleVersion": version,
                    "CFBundleShortVersionString": version,
                    "NSHighResolutionCapable": True,
                    "NSHumanReadableCopyright": "Drawing Studio contributors",
                }, f)
            for item in (native, bundle):
                subprocess.run(["codesign", "--force", "--sign", "-", str(item)], check=True)
            subprocess.run(["codesign", "--verify", "--strict", str(bundle)], check=True)
        else:
            entry = bundle / "share/applications/org.drawlikeescher.DrawingStudio.desktop"
            entry.parent.mkdir()
            entry.write_text(DESKTOP)
        bundle.rename(output)
    print(f"{target}: {output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--curriculum", choices=("studio", "pilot", "core"), default="studio", help="lessons to include")
    parser.add_argument("--engine", type=Path, required=True, help="official platform npm tarball, version 1.5.0")
    parser.add_argument("--output", type=Path, required=True, help="new installation directory or .app path")
    parser.add_argument("--binary", type=Path, help="already-built native drawing-studio (default: locked offline release build)")
    assemble(parser.parse_args())
