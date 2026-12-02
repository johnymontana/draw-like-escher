"""Measure complete local mtmd-cli requests for the pilot. Requires macOS or Linux."""
import argparse
import hashlib
import json
import os
import platform
import shutil
import struct
import subprocess
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REF = HERE.parent.parent / "content/studio/mug/art/study.png"
PROMPT = (
    "The first image is the reference. The second is a pencil study. "
    "Review only the empty shape inside the mug handle. If you cannot see the opening "
    "in both, ask for a new crop and stop. Otherwise give one visible observation, "
    "one pencil experiment, and a way to check it. Keep to three sentences."
)


def describe(path):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return dict(name=path.name, bytes=path.stat().st_size, sha256=digest)


def png_size(path):
    with path.open("rb") as stream:
        header = stream.read(24)
    if header[:8] != b"\x89PNG\r\n\x1a\n" or header[12:16] != b"IHDR":
        raise ValueError(f"Expected PNG file at {path}")
    return struct.unpack(">II", header[16:24])


def measure(command, prefix, timeout):
    start = time.monotonic()
    with prefix.with_suffix(".txt").open("xb") as out, prefix.with_suffix(".log").open("xb") as err:
        with subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=out, stderr=err) as p:
            timed_out = False
            while True:
                pid, status, usage = os.wait4(p.pid, os.WNOHANG)
                if pid:
                    p.returncode = os.waitstatus_to_exitcode(status)
                    break
                if time.monotonic() - start >= timeout:
                    timed_out = True
                    p.kill()
                time.sleep(.02)
    rss = usage.ru_maxrss if platform.system() == "Darwin" else usage.ru_maxrss * 1024
    return dict(exit=p.returncode, timed_out=timed_out, seconds_to_exit=round(time.monotonic()-start, 3),
                peak_process_rss_bytes=rss, stdout=prefix.name+".txt", stderr=prefix.name+".log")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("runner", "model", "projector", "license", "output"):
        parser.add_argument("--" + arg, type=Path, required=True)
    parser.add_argument("--host-description", required=True, help="Laptop, CPU/GPU, RAM, backend")
    parser.add_argument("--revision", required=True, help="Model source revision, conversion and quantization")
    parser.add_argument("--offline-confirmed", action="store_true", required=True,
                        help="Operator verified this machine is disconnected")
    parser.add_argument("--timeout", type=int, default=180)
    args = parser.parse_args()
    args.runner = args.runner.resolve(strict=True)
    for path in (args.runner, args.model, args.projector, args.license):
        if not path.is_file():
            parser.error(f"Required local file is missing: {path}")
    if args.timeout <= 0:
        parser.error("Timeout must be positive")
    args.output.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(args.license, args.output / "model-license.txt")
    version = subprocess.run([args.runner, "--version"], capture_output=True, text=True, timeout=15, check=True)
    report = dict(system=platform.platform(), host=args.host_description, model_revision=args.revision,
                  runner_version=(version.stdout+version.stderr).strip(),
                  networking_disabled_by_operator=True, prompt=PROMPT, runs=[])
    try:
        for case in ("rounded", "cropped"):
            drawing = HERE / "cases" / (case + ".png")
            if any("," in str(path) for path in (REF, drawing)):
                parser.error("This runner separates image inputs with commas; use a checkout path without a comma")
            command = [str(args.runner), "-m", str(args.model.resolve()), "--mmproj", str(args.projector.resolve()),
                       "--image", f"{REF},{drawing}", "-p", PROMPT,
                       "-n", "120", "--temp", "0", "--seed", "1"]
            for phase in ("first", "repeat"):
                result = measure(command, args.output / f"{case}-{phase}", args.timeout)
                report["runs"].append(dict(case=case, phase=phase, inputs=[png_size(REF), png_size(drawing)],
                                           command=command, **result))
                (args.output / "results.json").write_text(json.dumps(report, indent=2)+"\n")
                if result["exit"] or result["timed_out"]:
                    raise SystemExit(f"{case} {phase} failed; see {result['stderr']}")
    finally:
        report["artifacts"] = {key: describe(getattr(args, key)) for key in ("runner", "model", "projector", "license")}
        (args.output / "results.json").write_text(json.dumps(report, indent=2)+"\n")

if __name__ == "__main__":
    main()
