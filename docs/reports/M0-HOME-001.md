# M0-HOME-001 — Native Toolchain Readiness & Windows Build Environment

## Overall

`BLOCKED_PENDING_SYSTEM_PREREQUISITES`

Môi trường đã có Visual Studio/MSVC, Windows SDK và base Rust MSVC hoạt động ở mức probe. Chưa đạt M0 PASS vì pinned Windows requirements còn thiếu CMake và Spectre libraries, còn MSVC Rust toolchain chưa có các component/target được project pin khai báo.

## Source integrity and provenance

- Root: `D:\projects\orbit_ide`.
- Upstream baseline: official Zed v1.31.0, revision `d62d34e7670e83f6972ce583a54530bab66e8d9e`.
- Full native source present under `native/`; four Orbit crates present: `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent`.
- `native/Cargo.lock` SHA-256: `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`, matching expected value.
- `.tmp/native-minimal-pre-rebuild-01/` and `.tmp/M0-RECOVERY-001-backup-01/` present.
- Outer Git branch is `main`; working tree already contains uncommitted changes and generated-artifact status from earlier tasks. No reset, checkout, commit or overwrite was performed.

## Host resources

| Item | Snapshot |
| :--- | :--- |
| OS | Windows 11 IoT Enterprise LTSC, version 10.0.26100, build 26100, 64-bit |
| CPU | AMD Ryzen 7 4800H; 8 physical cores, 16 logical processors; 2.9 GHz reported max |
| RAM | 16,170,264 KB visible (~15.42 GiB); 3,817,128 KB free (~3.64 GiB) at final snapshot |
| Pagefile | `C:\pagefile.sys`; 10,023 MB allocated, 2,280 MB current, 2,295 MB peak at final snapshot |
| Commit counter | `\Memory\Committed Bytes In Use` unavailable; no commit-capacity claim made |
| GPU | NVIDIA GTX 1650 Ti driver 32.0.15.5597; AMD Radeon driver 31.0.21925.1001; MuMuPlayer virtual adapter 22.3.52.447 |
| C: | 161,061,269,504 bytes total; 10,072,276,992 bytes free (~9.38 GiB) |
| D: | 240,055,742,464 bytes total; 168,699,678,720 bytes free (~157.1 GiB) |
| E: | 350,524,272,640 bytes total; 123,134,750,720 bytes free (~114.7 GiB) |
| Cargo registry | 1,104,627,334 bytes (~1.03 GiB) |
| Pinned GNU toolchain | 2,289,854,728 bytes (~2.13 GiB) |
| Pinned MSVC toolchain | 626,127,480 bytes (~597 MiB) |
| `native/target` | Present but empty at audit snapshot; prior generated artifacts remain represented in pre-existing Git status |

Low free RAM and low C: headroom are resource risks for a later native build. D: has room for build artifacts, but no relocation was performed in this task.

## Pinned requirement audit

`native/docs/src/development/windows.md` requires rustup, Visual Studio/Build Tools with MSVC, Windows SDK >= 10.0.20348.0, CMake, and a Developer Command Prompt. It also lists C++ Spectre-mitigated libraries in the recommended component set. `native/rust-toolchain.toml` pins Rust 1.100.0 and declares rustfmt, clippy, rust-analyzer, rust-src plus three targets. `Cargo.lock` contains `cmake 0.1.56`, `aws-lc-sys` and `msvc_spectre_libs 0.1.3` evidence.

## Rust audit

Installed toolchains include `1.100.0-x86_64-pc-windows-gnu` and `1.100.0-x86_64-pc-windows-msvc`; the pre-existing GNU default was not changed. Direct MSVC checks passed:

- rustc 1.100.0, host `x86_64-pc-windows-msvc`.
- cargo 1.100.0.
- Installed MSVC components: cargo, rust-std, rustc.
- Missing MSVC project components: rustfmt, clippy, rust-analyzer, rust-src.
- Installed MSVC target: `x86_64-pc-windows-msvc` only.
- `rustfmt +MSVC` and `cargo +MSVC clippy --version` fail because components are not installed.
- A previous parallel rustup query caused component-install conflicts/rollback; no global default was changed and no further install was attempted.

GNU remains a separate baseline: the earlier REBUILD-004 report records 71 behavioral tests plus metadata/check/test/fmt/clippy PASS on GNU.

## Visual Studio, MSVC and SDK

`vswhere` found one complete, launchable Visual Studio Community 2022 instance at `C:\Program Files\Microsoft Visual Studio\2022\Community`, version 17.14.45 / installation version 17.14.37906.3, no reboot required. MSVC 14.44.35207 and Windows SDK 10.0.26100.0 were discovered from installer/filesystem metadata, not PATH inference.

In an isolated `VsDevCmd.bat -arch=x64 -host_arch=x64` process, `cl`, `link`, `lib`, `rc` and `mt` were found and reported versions successfully. `cmake` and `ninja` were not found. `vswhere -requires` confirmed the VC tools and Windows SDK instance, but not the CMake/Spectre component queries.

## Probe results

| Probe | Result |
| :--- | :--- |
| x64 C/C++ compile/link using `windows.h` and `kernel32.lib` | PASS |
| Windows resource compile using `rc.exe` | PASS |
| Rust MSVC compile/link using pinned 1.100.0 toolchain | PASS |
| MSVC cargo metadata, `--no-deps --locked` | PASS |
| Full native application build | NOT RUN by scope |
| Application launch/runtime/provider/network test | NOT RUN by scope |

## MSVC domain verification

Not run. The acceptance gate requires the missing required prerequisites to be resolved first. Therefore no MSVC check/test/fmt/clippy result is claimed. The GNU 71-test result is not substituted for MSVC verification.

## Recommended next build plan

After owner installs the missing prerequisites, rerun from an x64 Developer Command Prompt with a conservative initial parallelism of 2 jobs due to current RAM headroom. Then run the exact targeted four-crate metadata/check/test/fmt/clippy queue with `--locked`. Full Zed/Orbit application build remains a later gate and is not implied by targeted domain PASS.

## Owner actions

1. Install/enable CMake for the pinned workspace.
2. Install/verify MSVC C++ Spectre-mitigated libraries.
3. Install the declared Rust MSVC components and targets for `1.100.0` without changing global default.
4. Free C: space or place Cargo/build caches on D: before native build.
5. Rerun M0-HOME-001 and record the new evidence before M0-HOME-002.

## Files updated

- `docs/tasks/M0-HOME-001.md`
- `docs/architecture/NATIVE_TOOLCHAIN_MATRIX.md`
- `docs/architecture/HOME_ENVIRONMENT_AUDIT.md`
- `docs/architecture/HOME_BUILD_GUIDE.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/architecture/SOURCE_INVENTORY.md`
- `docs/STATUS.md`

