# Package Drawing Studio

The assembler builds for the operating system and CPU running it. It uses Python 3.11+, Cargo, the pinned Rust toolchain and the host’s GPUI build dependencies. On macOS, install Xcode including its Metal tools. Fetch the Cargo dependencies and the official Relate package once on the build machine. The release build and the installed studio then run offline.

From the repository root:

```sh
cargo fetch --locked
mkdir -p .studio-state/engine-packages
platform=$(python3 -c 'import platform; print(platform.system().lower()+"-"+{"x86_64":"x64","arm64":"arm64","aarch64":"arm64"}[platform.machine()])')
npm pack "@relate/relate-$platform@1.5.0" --pack-destination .studio-state/engine-packages
engine="$PWD/.studio-state/engine-packages/relate-relate-$platform-1.5.0.tgz"
```

The compiler includes the studio typefaces and a few Lucide icons from gpui-component in the executable. The assembler installs their licenses, the current lesson pack, teaching diagrams, photographs, paper briefs, and the platform’s in-process Relate engine. It checks the archive against the pinned npm SHA-512 for this platform. Supply a new output path to keep an earlier package intact.

## Linux

```sh
python3 packaging/assemble.py --engine "$engine" --output "$PWD/dist/drawing-studio"
tar -C dist -czf "dist/drawing-studio-$platform.tar.gz" drawing-studio
```

Extract the archive into a directory of your choice. Run `drawing-studio/bin/drawing-studio` from any working directory. Keep the adjacent `librelate_ffi.so` and the `share` directory in the extracted tree.

To add the application to a Linux user’s desktop menu, put the package’s `bin` directory on the desktop session’s PATH. Then install its application entry and its icon in the user’s hicolor theme:

```sh
desktop-file-install --dir="$HOME/.local/share/applications" \
  dist/drawing-studio/share/applications/org.drawlikeescher.DrawingStudio.desktop
mkdir -p "$HOME/.local/share/icons"
cp -R dist/drawing-studio/share/icons/hicolor "$HOME/.local/share/icons/"
```

Every studio window sets the Wayland app ID and the X11 window class `org.drawlikeescher.DrawingStudio`, so the running app and its tool windows show the same icon. The icon source and its provenance are in `crates/studio/assets/icon`.

The app selects Wayland or X11 from the session and requires a Vulkan driver with presentation support. To check either presentation backend, start the desktop entry on that session, draw two paper studies or import a photo, quit, and reopen the sketchbook. On each session, drag a PNG and a JPEG from the file manager onto the record form and save each. Confirm each numbered receipt appears on the same lesson step. Drop a text file to check the refusal message. In the Sketchbook, open one saved page, choose **Compare with another drawing**, then open the second page and verify both on the Light table. For an automated Wayland run, use the repository’s `qa/wayland_smoke.py` on the **installed** executable.

## macOS

```sh
python3 packaging/assemble.py --engine "$engine" --output "$PWD/dist/Drawing Studio.app"
open "dist/Drawing Studio.app"
```

The bundle carries its icon twice. `Contents/Resources/AppIcon.icns`, built with `iconutil` from the rendered sizes in `crates/studio/assets/icon`, serves macOS 11 to 15. `Assets.car`, compiled from `AppIcon.icon` by Xcode’s `actool`, serves macOS 26. Without `actool`, macOS 26 shows the icon on a grey platter, so assembly stops. Pass `--development` to package without it and see only a warning. Move the complete bundle to the desired location. The executable resolves the curriculum under `Contents/Resources/curriculum` and the engine under `Contents/Frameworks`. The assembler ad-hoc signs the bundled library and application and verifies the local signature. Public distribution with Developer ID and notarization requires the distributor’s credentials.

## Qualify a package

Run from outside the source checkout with `DLE_CURRICULUM_DIR` and `RELATE_LIB` unset. Disable network access. Record the OS, architecture, renderer or GPU and display protocol. Use a fresh user data directory. Before testing interruption, retain the two drawings, their captions and page numbers. Reopen the comparison, interrupt a pending save, restart, and confirm exactly one new attempt. For internal smoke tests `--binary /absolute/path/to/drawing-studio` packages an existing build through the same layout and digest checks.

## Curriculum selections

Pass `--curriculum pilot` for the nine-unit candidate, or `--curriculum core` for the fifteen foundations, sixteen workshop lessons and four independent projects. The default `studio` catalog also includes the line-weight warm-up, the side-lit reference study and the atlas capstone. The pilot and core catalogs keep only the topics they have lessons for, in the studio's order: both show Foundations, Escher, Maps, Nature and Sketching screens, without Atlas. Each installation includes its selected lessons and local resources. Demonstration stroke plans (`*.strokes.json`) and the drawings made only to be converted (`*.strokes.svg`) stay in the repository and are left out of every package; the built `.demo.json` files ship. Pilot study results and platform qualification are recorded separately in Relate.

## Run the Mac qualification

With Python 3.11+, Cargo/rustup and full Xcode with its Metal tools installed, run from the source checkout on the Mac:

```sh
python3 packaging/check_macos.py
```

The script creates a fresh installation and learner data directory outside the checkout. It fetches the architecture-matching official Relate engine and CLI at version 1.5.0, verifies pinned checksums, fetches the locked Rust dependencies, builds the app and checks its ad-hoc signature. Disconnect networking at the script prompt. The remaining tests run offline, including the installed dylib’s ability to restore a Linux-origin sketchbook. The script then opens the installed app for a guided comparison and restart check, force-stops only its own process after a deliberately failed import, and verifies the resulting graph counts after retry. A last guided step drops a PNG and a JPEG from the Finder onto the record form and the sketchbook, and a text file to check the refusal message. Share the printed `results.json` and, if needed, the failing excerpt of `build-and-tests.log`. The report records the host model and GPU without serial numbers. For a durable results location, pass `--results-dir /absolute/path/to/results`.

To qualify the 35-unit core on a Mac, run `python3 packaging/check_macos.py --curriculum core --check-print`. The runner checks the signed bundle's installed lesson IDs, asks the tester to open the four projects while disconnected, records their transfer pages, checks native VoiceOver and large text, exercises archive restore, and checks the electronic print output. The independent Mac-install follow-up holds the hardware report.

The Mac runner also generates `macos-1.5-sketchbook.zip` with synthetic data, then records its path and SHA-256 in `results.json`. Copy the ZIP to a Linux host and run `DLE_RELEASE_ARCHIVE=/absolute/path/to/macos-1.5-sketchbook.zip cargo test -p studio-library --test release_fixture -- --ignored` with the Linux `RELATE_LIB` selected to qualify the return journey.

Add `--check-print` to include the macOS print check. The runner uses the three disposable studies from the session check. Export the exercise and edition from the app, then use Safari’s **Print → PDF → Save as PDF**. The runner verifies the exported page counts with PDFKit and records both checksums in the results file. This check works offline without a physical printer.

## Third-party notices

Each package carries `licenses/THIRD-PARTY-NOTICES.txt` in its resources folder. The file names every Rust crate compiled into the studio for that target, and includes the licence text for each. The assembler generates it offline from the locked dependency set with `packaging/notices.py`. Packaging stops if a crate declares no licence, offers only licences outside the accepted permissive set, or has no licence text. A crate that ships no text uses the standard one in `packaging/license-texts`. Add a standard text there only after checking the crate's licence. Each crate distributed under MPL-2.0, such as `option-ext`, gets a statement saying where its source can be downloaded. To check every target without packaging, run `python3 packaging/notices.py --check`. The workspace test `third_party_notices` runs the same check, along with the other packaging tests.

The Relate engine ships no notice of its own: its npm archive declares Apache-2.0 in `package.json`, which `Relate-LICENSE.txt` covers for the engine's own crates. The third-party crates compiled into the engine are listed in `licenses/Relate-engine-NOTICES.txt`. That notice is generated from the dependency list embedded in the library (the cargo-auditable `.dep-v0` section). The assembler reads the list from the engine it installs and stops if the engine contains a crate the notice does not list. To record a new engine release or platform, run `python3 packaging/engine_notices.py --record "$engine" --target "$platform"`. Its crates' sources must be in the local Cargo registry. The evidence that the studio stays offline is in [the offline audit](../docs/evidence/offline-network-audit.md).

## Linux demonstration playback

Every Linux package profile presents demonstrations as manually stepped, captioned stills. The installer applies this rule to each bundled lesson, including development assemblies. The original stroke files stay in the pack so the Easel, Reading view and printouts can draw every still. A source checkout can play the recordings for hardware qualification.

Enable packaged playback only after recording frame times for Linux Intel and AMD graphics and a slower Mac in `docs/evidence/` and reviewing them against the accepted demonstration budget. macOS packages use the authored playback settings. [Demonstration decision](../docs/decisions/ADR/ADR-lesson-format-2-194173ff.md)
