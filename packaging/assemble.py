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

from engine_notices import NOTICE as ENGINE_NOTICE, check_library as check_engine_notice
from notices import generate as third_party_notices
from profiles import install_curriculum, limit_linux_playback

ROOT = Path(__file__).resolve().parents[1]
ENGINE_VERSION = "1.5.0"
# dist.integrity from the four @relate/relate-<platform> package manifests on npm.
SHA512 = {
    "linux-x64": "0hlRwt+Kd8WB5dnb6s3/Mx1FUbBK9ekmCgijWy9tS3UTK34x2ir/CBpGWtlGW6whsOOMR7jRu3+Q9B+svk6X+A==",
    "linux-arm64": "FGcFFFnE2KxXgvUcLvs9JaUBHneq+Ls+FFb8sNeZEeHsUUI/W76aGR4PuCXXxVsvmZfr2sS4Ay4IWCGTchaCAw==",
    "darwin-x64": "YIn5WmsGZ1kMV5W0O8mS4dvTr5rr4x4ISTZNheCTKNAKU9AF7qQnvY82uV+yMCT+t/mA+Lz+YG6AW0fRpGBBFQ==",
    "darwin-arm64": "wgnzgz8N3h1J4HdPLjIDByMS9Y2kvbZ37j/KyVi1WtxbbcGjr9rVaevBUrE1+E4x6jc/hxaPPDnh3caBi9mekw==",
}
APP_ID = "org.drawlikeescher.DrawingStudio"
# Every window sets the same app_id (Wayland) and WM_CLASS (X11), so a running studio
# shows this entry's icon.
DESKTOP = f"""[Desktop Entry]
Type=Application
Name=Drawing Studio
Comment=Practice pencil drawing in a paper sketchbook
Exec=drawing-studio
Icon={APP_ID}
StartupWMClass={APP_ID}
Terminal=false
Categories=Education;Art;
"""
ICON = ROOT / "crates/studio/assets/icon"
# iconutil names in an .iconset -> rendered PNG size (crates/studio/assets/icon/PROVENANCE.md).
ICONSET = {
    "icon_16x16.png": 16, "icon_16x16@2x.png": 32, "icon_32x32.png": 32, "icon_32x32@2x.png": 64,
    "icon_128x128.png": 128, "icon_128x128@2x.png": 256, "icon_256x256.png": 256,
    "icon_256x256@2x.png": 512, "icon_512x512.png": 512, "icon_512x512@2x.png": 1024,
}
LINUX_ICON_SIZES = (16, 32, 48, 64, 128, 256, 512)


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


def icon_png(size):
    return ICON / f"png/drawing-studio-{size}.png"


class IconError(ValueError):
    pass


def install_mac_icon(resources, work, release=True):
    """AppIcon.icns for macOS 11 to 15, and Assets.car for macOS 26. Returns the Info.plist keys.
    A release stops when Assets.car cannot be compiled; a development assembly warns."""
    iconset = Path(work) / "AppIcon.iconset"
    iconset.mkdir()
    for name, size in ICONSET.items():
        shutil.copy2(icon_png(size), iconset / name)
    subprocess.run(["iconutil", "--convert", "icns", "--output", str(resources / "AppIcon.icns"), str(iconset)],
                   check=True)
    keys = {"CFBundleIconFile": "AppIcon"}
    # macOS 26 puts an icon that brings its own shape on a grey platter. Xcode's asset compiler
    # turns the full-bleed Icon Composer document into Assets.car, which macOS 26 shapes itself.
    compiled = Path(work) / "icon-catalog"
    compiled.mkdir()
    result = subprocess.run(
        ["xcrun", "actool", "--errors", "--platform", "macosx", "--minimum-deployment-target", "11.0",
         "--target-device", "mac", "--app-icon", "AppIcon", "--output-partial-info-plist",
         str(compiled / "partial.plist"), "--compile", str(compiled), str(ICON / "AppIcon.icon")],
        text=True, capture_output=True)
    if result.returncode == 0 and (compiled / "Assets.car").is_file():
        shutil.copy2(compiled / "Assets.car", resources / "Assets.car")
        keys["CFBundleIconName"] = "AppIcon"
    else:
        problem = ("Xcode's actool could not compile AppIcon.icon, so macOS 26 would show the icon "
                   "on a grey platter. Install Xcode 26 or later for the native icon.\n"
                   + result.stdout + result.stderr)
        if release:
            raise IconError(problem + "\nA release needs it; pass --development to package without it.")
        print("warning: " + problem)
    return keys


def install_linux_icons(share):
    for size in LINUX_ICON_SIZES:
        folder = share / f"icons/hicolor/{size}x{size}/apps"
        folder.mkdir(parents=True)
        shutil.copy2(icon_png(size), folder / f"{APP_ID}.png")
    folder = share / "icons/hicolor/scalable/apps"
    folder.mkdir(parents=True)
    shutil.copy2(ICON / "drawing-studio.svg", folder / f"{APP_ID}.svg")


def minimum_macos(binary):
    """The deployment target the executable was linked for (LC_BUILD_VERSION minos)."""
    load = subprocess.run(["otool", "-l", str(binary)], text=True, stdout=subprocess.PIPE, check=True).stdout
    after = load.split("LC_BUILD_VERSION", 1)[1]
    return next(line.split()[1] for line in after.splitlines() if line.strip().startswith("minos"))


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
        # Stops the package when the engine holds a crate its notice does not cover.
        check_engine_notice(native.read_bytes())
        shutil.copy2(binary, binaries / "drawing-studio")
        install_curriculum(ROOT / "content/studio", resources / "curriculum", args.curriculum)
        if not mac:
            limit_linux_playback(resources / "curriculum")
        # Check the staged files and the final playback choices with the same loader as the app.
        subprocess.run(
            ["cargo", "run", "--quiet", "--locked", "--offline", "-p", "studio-curriculum",
             "--example", "check_pack", "--", str(resources / "curriculum")],
            cwd=ROOT, check=True,
        )
        notices = resources / "licenses"
        notices.mkdir()
        shutil.copy2(ROOT / "packaging/Relate-LICENSE.txt", notices)
        # The third-party crates compiled into the engine, from its own dependency list.
        shutil.copy2(ENGINE_NOTICE, notices)
        # Each bundled typeface's SIL Open Font License (crates/studio/assets/fonts/SOURCES.md).
        for licence in sorted((ROOT / "crates/studio/assets/fonts").glob("*-OFL.txt")):
            shutil.copy2(licence, notices)
        # gpui-component compiles a few Lucide icons, such as the field chevron, into the studio.
        shutil.copy2(ROOT / "packaging/Lucide-LICENSE.txt", notices)
        # Every Rust crate compiled into the executable, from the locked set for this target.
        # Raises, and so stops the package, when a crate has no recorded licence text.
        (notices / "THIRD-PARTY-NOTICES.txt").write_text(third_party_notices(target))
        if mac:
            with (ROOT / "crates/studio/Cargo.toml").open("rb") as f:
                version = tomllib.load(f)["package"]["version"]
            icon_keys = install_mac_icon(resources, work, release=not args.development)
            with (contents / "Info.plist").open("wb") as f:
                plistlib.dump({
                    "CFBundleDevelopmentRegion": "en",
                    "CFBundleDisplayName": "Drawing Studio",
                    "CFBundleExecutable": "drawing-studio",
                    **icon_keys,
                    "CFBundleIdentifier": APP_ID,
                    "CFBundleInfoDictionaryVersion": "6.0",
                    "CFBundleName": "Drawing Studio",
                    "CFBundlePackageType": "APPL",
                    "CFBundleShortVersionString": version,
                    "CFBundleVersion": version,
                    "LSApplicationCategoryType": "public.app-category.education",
                    "LSMinimumSystemVersion": minimum_macos(binaries / "drawing-studio"),
                    "NSHighResolutionCapable": True,
                    "NSHumanReadableCopyright": "Drawing Studio contributors",
                    "NSPrincipalClass": "NSApplication",
                    "NSSupportsAutomaticGraphicsSwitching": True,
                }, f)
            for item in (native, bundle):
                subprocess.run(["codesign", "--force", "--sign", "-", str(item)], check=True)
            subprocess.run(["codesign", "--verify", "--strict", str(bundle)], check=True)
        else:
            entry = bundle / f"share/applications/{APP_ID}.desktop"
            entry.parent.mkdir()
            entry.write_text(DESKTOP)
            install_linux_icons(bundle / "share")
        bundle.rename(output)
    print(f"{target}: {output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--curriculum", choices=("studio", "pilot", "core"), default="studio", help="lessons to include")
    parser.add_argument("--engine", type=Path, required=True, help="official platform npm tarball, version 1.5.0")
    parser.add_argument("--output", type=Path, required=True, help="new installation directory or .app path")
    parser.add_argument("--binary", type=Path, help="already-built native drawing-studio (default: locked offline release build)")
    parser.add_argument("--development", action="store_true",
                        help="a development package: warn instead of stopping when the macOS 26 icon cannot be compiled")
    assemble(parser.parse_args())
