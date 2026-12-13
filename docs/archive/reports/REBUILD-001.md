# REBUILD-001 Report

## Status

Environment: PARTIAL

Upstream Provenance: VERIFIED

Source Preservation: PASS

Foundation Reconstruction: COMPLETE

Workspace Validation: PASS

Recovery Compilation: PASS

Recovery Tests: PASS

Static Review: PASS

Native Application Build: NOT_RUN

Native Runtime: NOT_RUN

Overall: PASS

## Home Environment

Project root: `D:\projects\orbit_ide`. Host is Windows 11 IoT Enterprise S x64, AMD Ryzen 7 4800H with 8 physical/16 logical cores, NVIDIA GTX 1650 Ti plus AMD Radeon graphics. D: had 167,592,312,832 bytes free of 240,055,742,464 bytes at preflight.

The pre-existing default was `stable-x86_64-pc-windows-gnu` 1.100.1. Pinned `1.100.0-x86_64-pc-windows-gnu` was installed project-locally without changing the global default. MSVC compiler tools/CMake/Ninja were not available through the inspected command path; full native application build was intentionally not run.

## Toolchain Compatibility

- Pinned Rust: `rustc 1.100.0 (0ef1bc386 2026-11-09)`.
- Pinned target used: `x86_64-pc-windows-gnu`.
- `rustfmt` and `clippy` components: installed for pinned toolchain.
- `cargo check/test -p orbit_agent --locked`: PASS with pinned toolchain.
- `cargo fmt -p orbit_agent -- --check`: PASS with pinned toolchain.
- `cargo clippy -p orbit_agent --all-targets --locked`: PASS with pinned toolchain.

## Upstream Provenance

Official remote: `https://github.com/zed-industries/zed.git`.

`git ls-remote` verified tag `v1.31.0` resolves exactly to `d62d34e7670e83f6972ce583a54530bab66e8d9e`. Staging checkout reports the same detached HEAD and exact tag. The staging repository has no uncommitted changes, no submodules, 4,424 tracked files, `LICENSE-APACHE`, `LICENSE-GPL`, `rust-toolchain.toml`, and upstream `Cargo.lock` SHA-256 `2FC9E01E17EB5A88C720E889962DBF6FCA82EA21E371595BD2B55947463D9A1D`.

## Source Acquisition

Pinned source was shallow-cloned into `.tmp/zed-v1.31.0-rebuild-01`, never directly over `native/`. A separate `.tmp/orbit-native-rebuild-01` reconstruction was made by copying upstream tracked content without `.git`, build artifacts or personal files. The current `native/` was swapped only after staging contained the full tree and integrated recovery crate.

## Recovery Source Preservation

The previous minimal workspace was moved to `.tmp/native-minimal-pre-rebuild-01` and also retained in `.tmp/M0-RECOVERY-001-backup-01`. `orbit_agent` source was copied into the reconstructed workspace before formatting. Current-vs-backup hash differences are limited to the reconstructed manifest, lockfile and rustfmt changes in journal/orbit_agent/recovery/test files; the original remains available in backup/archive.

No source, backup or uncommitted pre-task change was overwritten. The old minimal `Cargo.lock` was not used as the upstream lockfile.

## Reconstructed Workspace

- Full upstream tree is present at `native/` with 4,424 upstream tracked paths from the pinned clone.
- `native/Cargo.toml` keeps upstream workspace and dependency graph, adds `crates/orbit_agent` as one member.
- `native/crates/orbit_agent/` is present with the preserved production source and tests.
- `orbit_core`, `orbit_models` and `orbit_tasks` were not created.
- `LICENSE-APACHE`, `LICENSE-GPL`, `rust-toolchain.toml`, `.cargo`, assets, extensions and upstream crates are present.
- `orbit_agent/Cargo.toml` uses explicit version `0.1.0`, upstream-compatible GPL license, and workspace lints. No production Rust source logic was rewritten.

## Workspace Validation

`cargo metadata --format-version 1 --no-deps` from `D:\projects\orbit_ide\native` passed with 265 packages/workspace members, `zed` present, `orbit_agent` present and workspace root correct. The default member remains upstream `zed`; no full application build was triggered.

## Cargo.lock Changes

Upstream lockfile hash before integration: `2FC9E01E17EB5A88C720E889962DBF6FCA82EA21E371595BD2B55947463D9A1D`.

Current native lockfile hash: `9136ADB3828FB88468175DE5624840E20A7A4F1DB94D94769059F13552D127C8`.

Line-level comparison against the pinned upstream lockfile shows only the four-line local package entry for `orbit_agent` (`name`, version and package boundary). No third-party dependency, checksum or unrelated package upgrade was added by the integration. The old minimal lockfile remains in the preservation archive.

## Compilation Results

Pinned command:

```text
cargo +1.100.0-x86_64-pc-windows-gnu check -p orbit_agent --locked
```

Exit code `0`; `orbit_agent` compiled in the full reconstructed workspace.

## Recovery Test Results

Pinned command:

```text
cargo +1.100.0-x86_64-pc-windows-gnu test -p orbit_agent --locked
```

Exit code `0`; 8 recovery tests passed, 0 failed, 0 ignored. Unit-test and doc-test harnesses had 0 tests. No provider API or real credentials were used.

## Formatting & Clippy

- `cargo +1.100.0-x86_64-pc-windows-gnu fmt -p orbit_agent -- --check`: PASS.
- `cargo +1.100.0-x86_64-pc-windows-gnu clippy -p orbit_agent --all-targets --locked`: PASS.
- Formatting changed only targeted `orbit_agent` source/test layout; behavior was rechecked afterward.
- No full-workspace formatting or broad refactor was performed.

## Git Hygiene & Source Inventory

Root `.gitignore` now excludes `**/target/`, `.tmp/`, local logs and environment files without ignoring `native/`, `Cargo.toml`, `Cargo.lock`, Rust source, tests or required assets. Upstream `native/.gitignore` remains intact.

The outer Git repository had a clean status at preflight. After reconstruction, upstream paths are visible as untracked source, the historical minimal native paths are modified/deleted as expected, and generated targets are ignored by native rules. No commit, push, reset, clean, stash apply or branch switch was performed.

Detailed paths and hashes are in `docs/architecture/SOURCE_INVENTORY.md`.

## Build Resource Observations

The 95.8 MB upstream staging tree and 4,424 tracked files fit within available D: space. Targeted `orbit_agent` verification completed quickly with the pinned GNU toolchain. Full Zed build prerequisites were not available through PATH and were outside scope; no full build was attempted.

## Changed Files

- `native/` — reconstructed upstream tree plus minimal `orbit_agent` integration.
- `.gitignore`.
- `docs/tasks/REBUILD-001.md`.
- `docs/reports/REBUILD-001.md`.
- `docs/architecture/HOME_ENVIRONMENT_AUDIT.md`.
- `docs/architecture/REBUILD_ROADMAP.md`.
- `docs/architecture/SOURCE_INVENTORY.md`.
- `docs/architecture/SOURCE_INTEGRITY_AUDIT.md` — historical M0 finding annotated with rebuild outcome.
- `AGENTS.md`.
- `docs/STATUS.md`.
- `docs/DECISIONS.md`.
- `docs/DEVELOPMENT_WORKFLOW.md`.
- `docs/architecture/UPSTREAM_BASELINE.md`.
- `docs/architecture/HOME_BUILD_GUIDE.md`.
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`.
- `docs/design/FEATURE_TRACEABILITY.md`.

Historical reports were retained.

## Remaining Integration Gaps

- `orbit_core`, `orbit_models` and `orbit_tasks` remain intentionally absent; they are REBUILD-002/003 scope.
- `orbit_agent` still owns standalone identity types and has no actual task-engine/router integration; REBUILD-004 will address shared boundaries.
- CORE-001-FIX identity/data isolation changes were not reapplied to upstream Zed; application identity waits for later `orbit_core` work.
- Full native application build, startup, data isolation and runtime verification remain M0-HOME scope.

## Risks & Blockers

- No critical blocker for REBUILD-001 acceptance: provenance, reconstruction, metadata and targeted recovery verification passed.
- Full Zed build may require MSVC/Windows SDK/CMake/Ninja and additional system setup; it was not installed or run in this task.
- Reconstructed source is not claimed identical to historical missing source; provenance is official upstream plus documented current integration changes.

## Proposed Local Git Checkpoint

After Product Owner review, create a local checkpoint containing the reconstructed upstream source, root ignore policy, `orbit_agent` manifest integration, current Cargo.lock and REBUILD documentation. Do not commit or push automatically in this task.

## Next Task

`REBUILD-002 — Core & Model Intelligence Reconstruction`.

Stop for Product Owner review; do not start REBUILD-002 automatically.
