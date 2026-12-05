#!/usr/bin/env python3
"""Build and interactively qualify a Drawing Studio bundle on a Mac."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
import urllib.request

from assemble import ENGINE_VERSION, ROOT, host_target
from profiles import CORE, WORKSHOPS

# The signed GitHub release v1.5.0 SHA256SUMS lists the standalone CLI separately from npm's embedded engine.
CLI = {
    "darwin-arm64": ("relate-darwin-arm64", "1f005bd8d1b7167446d6c95e4269905a331fa16197df86cb1476344fa1f03e5b"),
    "darwin-x64": ("relate-darwin-amd64", "eb2df5b75b48c0983ac075242bdfa94f986bea63a621bf4ee9b24c65fc18e855"),
}


def download(url, path):
    with urllib.request.urlopen(url, timeout=90) as response, path.open("xb") as out:
        shutil.copyfileobj(response, out)


def hardware():
    displays = json.loads(subprocess.check_output(["system_profiler", "-json", "SPDisplaysDataType"]))
    return {
        "macOS": platform.mac_ver()[0],
        "architecture": platform.machine(),
        "model": subprocess.check_output(["sysctl", "-n", "hw.model"], text=True).strip(),
        "graphics": [row.get("sppci_model", row.get("_name")) for row in displays["SPDisplaysDataType"]],
    }


def command(argv, cwd, log, env=None):
    print("+", " ".join(map(str, argv)), flush=True)
    with log.open("a") as transcript, subprocess.Popen(argv, cwd=cwd, env=env, text=True,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as proc:
        for line in proc.stdout:
            print(line, end="", flush=True)
            transcript.write(line)
        if proc.wait():
            raise RuntimeError(f"Command failed. See {log}")


def run(destination, check_print=False, curriculum="studio"):
    target = host_target()
    if target not in CLI:
        raise SystemExit("Run this check on the Mac being qualified.")
    destination.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="studio-mac-", dir=destination)).resolve()
    print(f"Check outputs: {work}", flush=True)
    report_path = work / "results.json"
    results = {"hardware": hardware(), "engine": ENGINE_VERSION, "curriculum": curriculum, "manual": {}}
    log = work / "build-and-tests.log"
    running = None

    def record():
        report_path.write_text(json.dumps(results, indent=2) + "\n")

    def checkpoint(key, question):
        passed = input(question + " [y/N] ").strip().lower() in ("y", "yes")
        results["manual"][key] = passed
        record()
        if not passed:
            raise RuntimeError(f"Check stopped at {key}. The report records the incomplete step.")

    try:
        record()
        package = f"relate-{target}"
        archive = work / f"{package}-{ENGINE_VERSION}.tgz"
        download(f"https://registry.npmjs.org/@relate/{package}/-/{archive.name}", archive)
        # The assembler authenticates the archive against its pinned SHA512 before extraction.
        asset, expected = CLI[target]
        cli = work / "relate"
        download(f"https://github.com/relatedb/relate/releases/download/v{ENGINE_VERSION}/{asset}", cli)
        with cli.open("rb") as handle:
            if hashlib.file_digest(handle, "sha256").hexdigest() != expected:
                raise RuntimeError("Relate CLI checksum mismatch")
        cli.chmod(0o755)
        command(["cargo", "fetch", "--locked"], ROOT, log)
        bundle = work / "Drawing Studio.app"
        command([sys.executable, ROOT / "packaging/assemble.py", "--engine", archive, "--curriculum", curriculum, "--output", bundle], ROOT, log)
        resources = bundle / "Contents/Resources/curriculum"
        catalog = json.loads((resources / "pack.json").read_text())
        lessons = {entry["id"]: entry for filename in catalog["lessons"]
                   for entry in [json.loads((resources / filename).read_text())]}
        if curriculum == "core" and set(lessons) != set(CORE):
            raise RuntimeError("Installed core catalogue differs from the release inventory")
        results["installed_lessons"] = list(lessons)
        command(["codesign", "--verify", "--strict", bundle], work, log)
        results["signed_bundle"] = True
        record()

        clean = os.environ.copy()
        for key in ("DLE_CURRICULUM_DIR", "RELATE_LIB", "DLE_VISION_PACK", "DLE_ARCHIVE_TEST_FIXTURE", "DLE_STUDIO_INWINDOW_MENU", "DLE_PILOT_LOOKUP"):
            clean.pop(key, None)
        clean.update(DLE_STUDIO_DATA_DIR=str(work / "studio-data"), PATH=f"{work}:{clean['PATH']}")
        outbound = work / "macos-1.5-sketchbook.zip"
        testing = dict(clean, RELATE_LIB=str(bundle / "Contents/Frameworks/librelate_ffi.dylib"),
                       DLE_ARCHIVE_TEST_FIXTURE=str(outbound))
        checkpoint("disconnected", "Disconnect Wi-Fi, Ethernet and other network links. Is this Mac offline?")
        command(["cargo", "test", "--locked", "--offline", "-p", "studio-library", "--", "--include-ignored"], ROOT, log, testing)
        results["embedded_tests_and_linux_archive"] = True
        with outbound.open("rb") as test_archive:
            results["archive_for_linux"] = {"path": str(outbound),
                                            "sha256": hashlib.file_digest(test_archive, "sha256").hexdigest()}
        record()
        exe = bundle / "Contents/MacOS/drawing-studio"
        graph = work / "studio-data/library/learner"

        def launch():
            return subprocess.Popen([exe], cwd=work, env=clean)

        def count(label):
            out = subprocess.check_output([cli, "query", "--database", graph, "--read-only", "--mode", "envelope",
                f"MATCH (n:{label}) RETURN count(n) AS count"], cwd=work)
            return json.loads(out)["rows"][0]["count"]

        def verify_count(key, label, expected):
            actual = count(label)
            results[key] = actual
            record()
            if actual != expected:
                raise RuntimeError(f"Expected {expected} {label} records, found {actual}")

        running = launch()
        checkpoint("saved_two", "The first launch opens on the mug lesson, on the Easel. Step through the demonstration. Press S to record a drawing and save the offered page 1 with Cmd-Return. Check the page 1 receipt on the same lesson step. Press S again, save page 2 with Cmd-Return and check the second receipt. Quit with Cmd-Q. Did both numbered pages save at the same step?")
        if running.wait(timeout=30) != 0:
            raise RuntimeError("Studio exited unexpectedly")
        verify_count("initial_attempts", "Attempt", 2)
        running = launch()
        checkpoint("returning_shell", "On the returning Desk, press Return on Continue lesson. Press F8 for the large across-desk instruction, then Escape. "
                   "Use Command+= until Display (F2) shows 200%. Check that the long heading wraps, that Page Down reaches the rest of the step and the footer stays reachable. "
                   "Close Display, press Command+0 and Command+4 for the Bench. Tab to Tile preview, press Return, then Escape. "
                   "Does the same studio window show the Bench again, with Tile preview focused? Press Command+1 to return to the Desk.")
        checkpoint("comparison_after_restart", "This launch opens on the Desk. Choose Sketchbook on the rail at the left (or press B), open one drawing, choose Compare with another drawing, select its partner and read both page numbers. Do both match?")
        missing = work / "arriving.png"
        print(f"Press Escape to leave the Light table, use Command+2 to return to the Easel, then press S to record a third drawing. Open More details and type this exact path under Or type the photo's full path, before the file exists:\n{missing}")
        checkpoint("failed_import_visible", "Save with Cmd-Return and leave the retry message visible. Ready to force-stop this test instance?")
        if running.poll() is not None:
            raise RuntimeError("The test application has already exited")
        running.kill()
        running.wait(timeout=20)
        verify_count("pending_after_interrupt", "PendingDrawing", 1)
        verify_count("attempts_after_interrupt", "Attempt", 2)
        shutil.copyfile(bundle / "Contents/Resources/curriculum/mug/art/observe.png", missing)
        running = launch()
        checkpoint("retried", "On restart, retry the recovered drawing. Check its photo and the two earlier pages, then quit with Cmd-Q. Did the comparison survive?")
        if running.wait(timeout=30) != 0:
            raise RuntimeError("Studio exited unexpectedly")
        verify_count("attempts_after_retry", "Attempt", 3)
        verify_count("pending_after_retry", "PendingDrawing", 0)
        dropped_png, dropped_jpeg, not_photo = (work / f"page-drop.{ext}" for ext in ("png", "jpg", "txt"))
        shutil.copyfile(bundle / "Contents/Resources/curriculum/mug/art/observe.png", dropped_png)
        command(["sips", "-s", "format", "jpeg", dropped_png, "--out", dropped_jpeg], work, log)
        not_photo.write_text("Not a photo\n")
        running = launch()
        subprocess.run(["open", "-R", dropped_png], check=False)
        checkpoint("photo_drop", "Press S to open the record form. Press Tab in the studio, then drag page-drop.png from Finder directly onto the form. Confirm the photo is attached and save with Cmd-Return. "
                   "Press B to open the Sketchbook. With no draft open, press Tab in the studio immediately before dragging page-drop.txt onto the window, then drag page-drop.jpg and save. "
                   "Press S and drag page-drop.txt onto the form. "
                   "Did both photos appear in the sketchbook and did the text file get a plain message both times? Then quit with Cmd-Q.")
        if running.wait(timeout=60) != 0:
            raise RuntimeError("Studio exited unexpectedly")
        verify_count("attempts_after_drop", "Attempt", 5)
        if curriculum == "core":
            running = launch()
            for *_, project in WORKSHOPS:
                lesson = lessons[project]
                print(f"Choose {lesson['title']} in the catalogue. Open its illustrated step, inspect its local reference, "
                      "use the independent prompt, record a synthetic drawing, then return to the catalogue.")
                checkpoint(project, "Did the reference, transfer prompt and saved page open while disconnected?")
            checkpoint("voiceover", "With VoiceOver, follow the room rail to the Sketchbook, open a saved drawing and "
                       "activate a named control. In the Easel, change text to 200%, reach the current instruction "
                       "and navigate back. Did focus and spoken names track each change?")
            checkpoint("core_archive_ui", "Open backup and restore, export the disposable sketchbook as a ZIP and "
                       "restore to a new empty folder. Did the restored sketchbook contain the four workshop pages? "
                       "Return to the original disposable sketchbook, then quit with Cmd-Q.")
            if running.wait(timeout=60) != 0:
                raise RuntimeError("Studio exited unexpectedly")

        if check_print:
            results["print"] = {"complete": False}
            paths = [work / f"{name}.{kind}" for name in ("exercise", "edition") for kind in ("html", "pdf")]
            exercise_html, exercise_pdf, edition_html, edition_pdf = paths
            running = launch()
            print(f"Press L to open the catalogue, select The shape inside a handle, and open the mug lesson’s first illustrated stage. Press K. In the Print exercise card sheet, save to {exercise_html}, then press Escape to return to the lesson.")
            print(f"In the Sketchbook, open Portfolio and include only the original exercise drawings on pages 1, 2 and 3 in your edition. Use Print edition. In its sheet, save to {edition_html}, then press Escape to return to the edition.")
            checkpoint("print_html_export", "Did both sheets show Saved and return to the same studio window on Escape?")
            for path in [exercise_html, edition_html]:
                html = path.read_text(encoding="utf-8")
                if "data:image/png;base64," not in html:
                    raise RuntimeError(f"Missing embedded image in {path}")
                subprocess.run(["open", "-a", "Safari", path], check=True)
            print(f"In Safari, print the exercise to {exercise_pdf} and the edition to {edition_pdf} using PDF > Save as PDF.")
            checkpoint("print_visual", "Inspect the previews. Is the exercise text clear above its grayscale illustration? Do the edition captions, blank paper panels, page references and sheet break all fit?")
            pdf_check = """
import Foundation
import PDFKit
for input in CommandLine.arguments.dropFirst() {
    guard let pdf = PDFDocument(url: URL(fileURLWithPath: input)) else { exit(1) }
    print(pdf.pageCount)
}
"""
            counts = subprocess.check_output(["swift", "-e", pdf_check, str(exercise_pdf), str(edition_pdf)], text=True)
            pages = [int(count) for count in counts.split()]
            if pages != [1, 2]:
                raise RuntimeError(f"Expected one exercise page and two edition pages, found {pages}")
            results["print"] = {"complete": True, "pages": pages,
                                "pdfs": {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                                         for path in [exercise_pdf, edition_pdf]}}
            record()
        results["complete"] = True
        record()
    except (EOFError, KeyboardInterrupt, OSError, RuntimeError, subprocess.SubprocessError) as exc:
        results["error"] = str(exc)
        raise
    finally:
        if running is not None and running.poll() is None:
            running.terminate()
        record()
        print(f"Share {report_path} and the last error from {log} if a check failed.", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--results-dir", type=Path, default=Path(tempfile.gettempdir()),
                        help="parent for a new test installation, evidence and disposable learner data")
    parser.add_argument("--check-print", action="store_true",
                        help="also inspect the installed studio’s exercise and edition using Safari’s Save as PDF; no printer required")
    parser.add_argument("--curriculum", choices=("studio", "core", "pilot"), default="studio",
                        help="build this profile and also qualify all workshop projects for core")
    args = parser.parse_args()
    run(args.results_dir, check_print=args.check_print, curriculum=args.curriculum)
