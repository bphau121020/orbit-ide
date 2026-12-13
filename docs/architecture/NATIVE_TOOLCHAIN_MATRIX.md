# Native Toolchain Matrix — M0-HOME-001

## M0-HOME-001-FINAL update — 2026-12-12

| Component | Current evidence | Status |
| :--- | :--- | :--- |
| CMake/Ninja | CMake 3.31.6-msvc6, Ninja 1.12.1; D: fixture configure/build PASS | PASS |
| Spectre metadata | `vswhere` reports required VS component | PASS_WITH_CONFLICT |
| Spectre payload/link | Expected `lib\spectre\x64` absent; strict crate fixture fails | BLOCKED |
| Resource readiness | ~3.15 GiB RAM free; D: ~157.0 GiB free | PASS_WITH_RISK |
| Native readiness overall | All prerequisites required for pinned native build | BLOCKED_SPECTRE_RUNTIME |

## HOME-MODE-001 update — 2026-12-12

| Thành phần | Trạng thái mới |
| :--- | :--- |
| Rust MSVC components/targets | PASS; all declared components and targets installed for pinned 1.100.0 |
| MSVC targeted domain gate | PASS; metadata/check/test/fmt/clippy, 99 tests pass |
| CMake | BLOCKED; VS Installer modification requires elevation and did not complete |
| Spectre libraries | BLOCKED; VS Installer modification requires elevation and did not complete |
| Full native app readiness | PARTIAL; not claimed until CMake/Spectre are resolved |

Snapshot audit: 2026-12-09, Windows home environment. Authority for pinned source requirements is `native/docs/src/development/windows.md`, `native/rust-toolchain.toml`, `native/Cargo.toml` and `native/Cargo.lock`; latest upstream requirements are not used.

| Thành phần | Phân loại | Bằng chứng pinned source/installer | Trạng thái audit |
| :--- | :--- | :--- | :--- |
| Windows x64 | Required | Zed Windows guide; native target | Windows 11 IoT Enterprise LTSC build 26100 x64 — PASS |
| Rust channel/host | Required | `rust-toolchain.toml`: `1.100.0`, minimal; MSVC target needed for Windows | `1.100.0-x86_64-pc-windows-msvc` rustc/cargo/std hiện diện — PARTIAL |
| Rust components | Required | `rustfmt`, `clippy`, `rust-analyzer`, `rust-src` declared by pinned file | MSVC toolchain chỉ có cargo/std/rustc; thiếu 4 component — BLOCKED |
| Rust targets | Required for declared workspace matrix | `wasm32-wasip2`, `wasm32-unknown-unknown`, `x86_64-unknown-linux-musl` declared | Chưa hiện diện trên MSVC toolchain — BLOCKED |
| MSVC C++ x64 | Required | Pinned Windows guide yêu cầu MSVC x64/x86 build tools | VS 2022 Community 17.14.45, MSVC 14.44.35207; `cl/link/lib` PASS trong DevCmd |
| Windows SDK | Required | Pinned guide yêu cầu SDK >= 10.0.20348.0; installed component list yêu cầu Windows 11 SDK 26100 | SDK 10.0.26100.0, `rc/mt`, header/lib probe PASS |
| CMake | Required | Pinned guide ghi rõ required bởi `wasmtime-c-api-impl`; lock có `cmake 0.1.56`, `aws-lc-sys` build dependency | Không có trong PATH hoặc VS integrated CMake — BLOCKED |
| Spectre-mitigated libraries | Required for pinned Windows component set | Pinned guide yêu cầu VS Spectre libs; lock có `msvc_spectre_libs 0.1.3` | `vswhere -requires ...Spectre` không trả instance — BLOCKED/UNVERIFIED |
| Ninja | Optional/conditional | Không được pinned Windows guide yêu cầu trực tiếp | Không có trong PATH/VS CMake directory; chưa chặn riêng nếu CMake generator không chọn Ninja |
| Git | Required | Repository/source workflow | Git 2.56.0.windows.4 — PASS |
| clang/libclang | Conditional | `clang-sys` có trong lock; clang còn phục vụ extension grammar/WASI paths | Không phát hiện; cần xác minh khi feature/build script tương ứng được gọi |
| Perl | Conditional | Không có requirement trực tiếp trong pinned Windows guide | Không phát hiện; không chặn M0 hiện tại |
| NASM | Conditional | Không có requirement trực tiếp trong pinned Windows guide | Không phát hiện; không chặn M0 hiện tại |
| Long paths | Required risk control | Windows source tree có path sâu; chỉ được inspect trong task | `LongPathsEnabled=1`; Git `core.longpaths` không được đặt rõ; không thay đổi registry/config |
| Developer environment | Required for build | Pinned guide yêu cầu khởi tạo VS developer shell trước compile | `VsDevCmd.bat -arch=x64 -host_arch=x64` PASS |
| RAM/pagefile | Resource gate | Build resource planning | 15.42 GiB visible, 3.64 GiB free tại snapshot; pagefile 10,023 MB allocated; memory headroom thấp |
| Disk | Resource gate | Build/cache planning | C: 9.38 GiB free; D: 157.1 GiB; E: 114.7 GiB. C: không phù hợp cho cache lớn nếu không dọn trước |

## Exact probe evidence

- `cl.exe`: Microsoft C/C++ Optimizing Compiler 19.44.35230 x64.
- `link.exe`: Microsoft Incremental Linker 14.44.35230.0.
- `rc.exe`: Windows Resource Compiler 10.0.10011.16384.
- `mt.exe`: Microsoft Manifest Tool chạy được.
- C/C++ probe compile-link với `windows.h` và `kernel32.lib`: PASS.
- Resource probe với `rc.exe`: PASS.
- Rust probe với `cargo +1.100.0-x86_64-pc-windows-msvc build --offline`: PASS.
- `cargo +1.100.0-x86_64-pc-windows-msvc metadata --no-deps --locked`: PASS.

## Gate

M0-HOME-001 chỉ chuyển sang `PASS` sau khi CMake, Spectre libraries và MSVC Rust components/targets được bổ sung, rồi targeted four-crate MSVC check/test/fmt/clippy chạy thành công. Không dùng probe tối thiểu hoặc GNU baseline để suy ra full native readiness.

