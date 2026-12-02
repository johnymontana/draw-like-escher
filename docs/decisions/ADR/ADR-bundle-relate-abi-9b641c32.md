---
type: ADR
issue_ids:
  - I-attempt-store
  - I-linux-package
  - I-mac-package
name: ADR-bundle-relate-abi-9b641c32
proposed_on: 2026-12-02
status: proposed
title: Ship the official Relate shared library with each native studio build
REFINES:
  - "[[ADR/ADR-learner-library-e4fb4238]]"
---

## Context

The drawing studio needs a local Relate writer for its sketchbook. Linux and macOS packages must carry an engine for the same CPU architecture as the native application.

## Options considered

One option is to link the engine into the executable as a Rust dependency. This removes the shared-library lookup and foreign-function boundary while adding the database engine and its dependencies to the studio build. Relate also publishes its Rust engine behind a versioned C ABI as platform archives. That option requires an explicit packaging step and a small binding to manage result ownership, errors and transactions.

## Proposed choice

Bundle the official 1.5.0 platform library and check ABI version 2 before resolving its database functions. The packager verifies the platform archive digest and places the library beside the Linux executable or under the macOS bundle’s Frameworks directory. A named Rust worker owns the connection and all borrowed engine values. The existing project coordination CLI remains useful for independently inspecting learner test artifacts.

## Consequences and verification

An update must pin a new package digest for each supported target and repeat the embedded restart, interruption, media and transaction tests. Linux package tests exercised a native window in a disconnected namespace with the engine loaded from the installed tree. The macOS signing and hardware qualification is tracked separately. Revisit direct Rust linkage if upstream ABI changes, packaging cost or target coverage make that approach simpler.

## Implementation evidence

The current assembler verifies the published archive digest for each supported OS and CPU. The Linux package loaded that library from the installation tree during offline save, restart, and recovery tests. The macOS runner builds and signs the bundle and checks its installed library on the target machine. The implementation uses this choice while formal adoption of the proposal and the Mac hardware result are pending. [Runtime binding](../../../crates/library/src/engine.rs) · [Package assembly](../../../packaging/assemble.py) · [Mac check](../../../packaging/check_macos.py)
