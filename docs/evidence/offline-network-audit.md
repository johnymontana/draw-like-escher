# Offline audit of the upgraded studio: evidence for ADR-offline-studio-5cb7ce60

Issue `I-dependency-audit`, branch `issue/packaging`. Run on 2026-12-03 on one Mac: Apple M4 Max, macOS 26.7.3 (25G342), Rust 1.100.1, `gpui-pre` 0.3.15 and `gpui-component` 0.12.0. **Observed** marks what a run, log or capture shows. **Inferred** marks a reading of source or a conclusion drawn from what was observed. Raw logs and captures are kept on that Mac under `.studio-state/evidence/I-dependency-audit/`, which is not versioned. Paths below are relative to that folder.

## The claim

The accepted note [ADR-offline-studio-5cb7ce60](../decisions/ADR/ADR-offline-studio-5cb7ce60.md) decides on a native studio whose core sequence works with the laptop disconnected, and asks that the installed starter lesson and its review be tested with networking disabled before a release is qualified. The GPUI upgrade (ADR-accessibility-architecture) compiled in an HTTP client crate, notification crates and an async networking crate. The question here is whether any of them makes the running studio use the network.

## Result on macOS

**The studio opened no network socket and listened on no port in three full sessions, and it ran normally with all networking denied.** Each session launched the studio, stepped through the starter lesson, recorded a drawing with a page photo (a synthetic 480 x 360 PNG entered as a typed path), exported a sketchbook backup, saved the printable exercise card, and quit. Each ran with a disposable `HOME` and learner data directory.

| Session | Binary | Observed |
| --- | --- | --- |
| `run1` | debug build from the worktree | 619 `lsof -i` samples at 0.2 s intervals, none with an internet socket. `nettop -p` logged no socket for the process. Full `lsof -p` before quit: 49 regular files, one directory, `/dev/null`, and no socket of any kind. |
| `run2` | the same build under `sandbox-exec` with `(allow default) (deny network*)` | Every step completed: drawing saved with photo, `backup.zip` written, card saved (`shots/r2-*.png`). 293 `lsof -i` samples, none with an internet socket. The kernel log holds no Sandbox denial for `drawing-studio` in that window (`run2/sandbox-denials.log`). The only socket in `lsof -p` was file descriptor 0, the launching shell's stdin. |
| `run3` | the assembled, ad-hoc signed `Drawing Studio.app` from this branch, run from `Contents/MacOS` so that it has its bundle identifier, with `RELATE_LIB` and `DLE_CURRICULUM_DIR` unset | 210 `lsof -i` samples and `nettop`, no socket. Full `lsof -p` before quit: no socket. |

Controls: the same sampler and `nettop` caught a Python process's listening and connected loopback sockets (`control/lsof.log`, `control/nettop.csv`). Under the same sandbox profile Python's `bind` and `connect` both failed with "Operation not permitted", and the kernel logged `deny(1) network-bind` and `deny(1) network-outbound` for it (`control/sandbox-python.txt`). The log query therefore sees denials when they happen.

Not covered: the Reading view (F1) and Help > Keyboard Shortcuts hand a local `file://` page to the default browser through Launch Services. The browser is a separate process and was not opened in these runs, so that the session did not touch the user's browser. The optional vision coach runs as a separate local process and was not part of the session.

## What is compiled in that could use a network, and why it stays inert

The release executable imports **no** socket entry point from libSystem: `socket`, `connect`, `bind`, `listen`, `accept`, `getaddrinfo`, `sendto` and `recvfrom` are all absent from `nm -u` (observed, `linked-symbols.txt`). The linker dropped the unreachable networking code. Dependency paths for each crate below are in `net-capable-crates.txt`.

- **`gpui-pre-http-client`** (both platforms, a required dependency of `gpui-pre`). It holds the `HttpClient` trait and request types only, with no transport. GPUI installs `NullHttpClient`, which fails every request with "No HttpClient available", unless the app calls `with_http_client`. The studio never does, and no studio code loads an image from a URL. (Inferred from `gpui-pre-0.3.15/src/app.rs` and the crate's source.)
- **`smol` and `async-net`** (both platforms, via `gpui-base`, whose `smol` dependency uses default features). `async-net` only wraps sockets that a caller opens. Nothing in the studio, GPUI or gpui-component opens one, as the missing socket imports confirm.
- **`objc2-user-notifications` and UserNotifications.framework** (macOS, via `gpui-pre-macos`). The notification centre is touched only when an app calls `show_system_notification` or registers a notification response handler, and even then it is skipped outside an app bundle. The studio does neither. Posting local notifications would not use the network in any case.
- **CloudKit.framework** (macOS) is linked because `gpui-base` enables the default features of `objc2-app-kit`, which include `objc2-cloud-kit` bindings. No code in the studio, GPUI or gpui-component names a CloudKit class (inferred from a source search), and no CloudKit symbol is imported.
- **`notify`** (both platforms, via `gpui-component`) is a file-system watcher used by gpui-component's theme registry to watch a theme folder. The studio does not use the theme registry.
- **Linux only: `zbus` 5 and 6, `socket2`, `ashpd`, `notify-rust`, `accesskit_unix`.** These speak D-Bus over the session bus's Unix-domain socket, for the accessibility bus, desktop portals (file chooser, opening a URI, appearance settings) and notifications. That is local inter-process communication, not a network connection. It would reach a network only if the session's `DBUS_SESSION_BUS_ADDRESS` named a `tcp:` transport, which desktop sessions do not do by default.

## Features turned off

The studio's direct dependency `gpui-pre-platform` now sets `default-features = false`. Its only default, `multithreaded`, enables thread support in the WebAssembly platform crate. Removing it dropped `wasm_thread` from `Cargo.lock`, and nothing else in the lockfile changed. Turning off the defaults of `gpui-pre` on the studio's side would change nothing, because `gpui-component`, `gpui-base` and `gpui-kit-assets` depend on it with default features. Its defaults are `font-kit`, `wayland` and `x11`, which the studio needs, and `windows-manifest`, which applies only to Windows builds. `gpui-component`'s one default feature selects `gpui-pre` and is required. Its optional features (speech, syntax highlighting, tree-sitter grammars) are already off. No other dependency of the studio has a network feature enabled.

## Third-party notices

`packaging/notices.py` writes `THIRD-PARTY-NOTICES.txt` into the licences folder of every package. It uses the locked, offline `cargo tree` of the studio for the package's target and the licence fields from `cargo metadata`, with no network access and no extra tools. For each crate it includes the licence text the crate ships for the licence used, or, when the crate ships none, the standard text from `packaging/license-texts` (MIT, Apache-2.0 and Zlib, used for 44 crates across the four targets, among them the objc2 family, accesskit and taffy). Where a crate offers a choice, a licence outside the accepted permissive set is skipped: `self_cell` is used under Apache-2.0, not GPL-2.0-only. `option-ext` is MPL-2.0 only. Its source is available from the repository named on its line. Counts: 367 crates for darwin-arm64, 369 for darwin-x64, 456 for linux-arm64 and 459 for linux-x64. The assembler stops when a crate declares no licence or has no text. The workspace test `third_party_notices` runs the generator for all four targets. With the standard MIT text removed, it failed and named block2, objc2 and nine other crates (`notice-guard-negative.txt`).

## Outstanding

- **Linux.** Repeat the session on an installed Linux package under Wayland and under X11, watching with `ss -tunap` or `lsof -i -a -p <pid>`, then once more inside a network namespace with no interfaces (`unshare -rn`). Expect only Unix-domain D-Bus sockets. Confirm that `share/draw-like-escher/licenses/THIRD-PARTY-NOTICES.txt` is present in the assembled Linux tree. None of this can be run on this Mac.
- The bundled Relate engine (`librelate_ffi`) ships under its own licence file. This audit did not inventory the Rust crates compiled into that prebuilt library.
