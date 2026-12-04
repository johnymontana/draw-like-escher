"""Count native save announcements across the sheet-to-drawer transition.

Run inside a private AT-SPI session with a packaged studio binary, a software
Vulkan ICD and the dependencies of wayland_smoke.py. The compositor sends keys
only to its new studio and each run uses a fresh temporary learner library.
"""

import argparse
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


def check(binary, icd, size):
    announcements = []

    def received(event):
        try:
            if event.source.get_application().get_name() == "drawing-studio":
                announcements.append(event.any_data)
        except GLib.Error:
            pass  # The source may disappear while the test window is quitting.

    Atspi.init()
    listener = Atspi.EventListener.new(received)
    listener.register("object:announcement")
    context = GLib.MainContext.default()
    try:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            settings = root / "data" / "drawingstudio"
            settings.mkdir(parents=True)
            (settings / "presentation.json").write_text(json.dumps({
                "size": {100: 0, 200: 4}[size], "reduced_motion": True,
                "left_handed": False, "look": "daylight",
            }))
            smoke = Path(__file__).with_name("wayland_smoke.py")
            args = [
                sys.executable, str(smoke), str(binary), "--icd", str(icd),
                "--frames", str(root / "frames"), "--data", str(root / "data"),
                "wait", "s", "wait", "save", "wait", "esc", "wait",
            ]
            env = dict(os.environ, DLE_STUDIO_DATA_DIR=str(settings))
            with subprocess.Popen(args, env=env) as studio:
                while studio.poll() is None:
                    while context.pending():
                        context.iteration(False)
                    time.sleep(0.02)
                if studio.returncode:
                    raise RuntimeError(f"The private Wayland session exited {studio.returncode}")
    finally:
        listener.deregister("object:announcement")
    count = announcements.count("Drawing saved to your sketchbook.")
    if count != 1:
        raise RuntimeError(f"At {size}% expected one save announcement, got {count}: {announcements}")
    print(f"{size}%: one save and one native announcement across Escape.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--icd", type=Path, required=True)
    args = parser.parse_args()
    for size in [100, 200]:
        check(args.binary, args.icd, size)
