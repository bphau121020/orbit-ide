# HOME_BUILD_GUIDE — CORE-001

## M0-HOME-001-FINAL result

CMake/Ninja and the standard MSVC/SDK tools are ready, but Spectre runtime libraries are not actually usable: the strict `msvc_spectre_libs` fixture cannot find `VC\Tools\MSVC\14.44.35207\lib\spectre\x64`. Do not start the native baseline build until that fixture passes.

## Proposed M0-HOME-002 command

Run from an x64 Visual Studio Developer Command Prompt in `D:\projects\orbit_ide\native`, with the pinned toolchain and D: target output:

```cmd
cargo +1.100.0-x86_64-pc-windows-msvc --config .cargo/bundle-config.toml build --release --package zed --target x86_64-pc-windows-msvc --locked -j 1
```

Expected package/binary/profile: package `zed`, binary `zed.exe`, release profile. Expected artifact: `D:\projects\orbit_ide\native\target\x86_64-pc-windows-msvc\release\zed.exe`.

## HOME-MODE-001 current reactivation

- Rust MSVC pinned toolchain is now complete: `rustfmt`, `clippy`, `rust-analyzer`, `rust-src`, `wasm32-wasip2`, `wasm32-unknown-unknown` and `x86_64-unknown-linux-musl` are installed.
- Run native Cargo commands from an x64 VS Developer Command Prompt. The verified command set uses `cargo +1.100.0-x86_64-pc-windows-msvc` and `-j 2`.
- Targeted four-crate metadata/check/test/fmt/clippy passed on MSVC; 99 tests passed and no doc-test failed.
- CMake and Spectre libraries are still required for the full pinned native workspace. A non-elevated VS Installer modify attempt returned exit 1 and did not add either component.
- Owner must run VS Installer elevated to add `Microsoft.VisualStudio.Component.VC.CMake.Project` and `Microsoft.VisualStudio.Component.VC.Runtimes.x86.x64.Spectre`; do not change global PATH/registry or global Rust default as a workaround.
- Do not start full native application build or launch until that prerequisite gate is closed.

## M0-HOME-001 current gate

The current task is an audit gate, not a native build instruction. Do not use the historical installation steps below as evidence that the current host is ready. Current result: `BLOCKED_PENDING_SYSTEM_PREREQUISITES`.

Pinned source evidence:

- `native/docs/src/development/windows.md` requires MSVC C++ tools, Windows SDK >= 10.0.20348.0, CMake and a VS Developer Command Prompt.
- `native/rust-toolchain.toml` pins Rust 1.100.0 and declares `rustfmt`, `clippy`, `rust-analyzer`, `rust-src`, `wasm32-wasip2`, `wasm32-unknown-unknown` and `x86_64-unknown-linux-musl`.
- `native/Cargo.lock` contains `cmake 0.1.56`, `aws-lc-sys` and `msvc_spectre_libs 0.1.3` evidence.

Current audit:

- VS 2022 Community 17.14.45, MSVC 14.44.35207 and Windows SDK 10.0.26100.0 are available.
- `VsDevCmd.bat -arch=x64 -host_arch=x64` is required before compile; direct PATH inspection is not sufficient.
- CMake and Ninja are not available. CMake is a blocker because the pinned guide marks it required by `wasmtime-c-api-impl`.
- MSVC Spectre libraries were not confirmed by `vswhere`; treat them as a blocker until installed/verified.
- MSVC Rust toolchain is base-only; do not change global default. Install only the pinned missing components/targets after owner approval.
- `LongPathsEnabled=1` is already present. Do not change registry or global Git config in this task.

After prerequisites are resolved, use a fresh x64 Developer Command Prompt and start with two Cargo jobs because the last snapshot had only ~3.64 GiB free RAM and ~9.38 GiB free on C:. Run targeted four-crate MSVC metadata/check/test/fmt/clippy first. Do not infer full native application build or runtime from those results.

## M0-HOME gate after REBUILD-004

REBUILD-004 completed source-level GNU verification for all four Orbit domain crates. This does not prove MSVC compiler, Windows SDK, CMake/Ninja, native application build, provider runtime, durable restart recovery or startup isolation.

The next task is `M0-HOME-001` — Native Toolchain Readiness. Verify prerequisites on the home machine before any native application build. Do not treat the domain test suite as native runtime evidence.

## REBUILD-001 verification record

The native foundation was reconstructed from official Zed `v1.31.0` at commit `d62d34e7670e83f6972ce583a54530bab66e8d9e`. The targeted recovery verification commands are:

```cmd
rustup toolchain install 1.100.0-x86_64-pc-windows-gnu --profile minimal --no-self-update
cargo +1.100.0-x86_64-pc-windows-gnu metadata --format-version 1 --no-deps
cargo +1.100.0-x86_64-pc-windows-gnu check -p orbit_agent --locked
cargo +1.100.0-x86_64-pc-windows-gnu test -p orbit_agent --locked
cargo +1.100.0-x86_64-pc-windows-gnu fmt -p orbit_agent -- --check
cargo +1.100.0-x86_64-pc-windows-gnu clippy -p orbit_agent --all-targets --locked
```

REBUILD-001 đã chạy các lệnh trên thành công. Không chạy `cargo build --release`, không chạy native application và không đánh dấu runtime/data isolation PASS.

## M0 recovery integrity gate

Trước khi chạy full native verification, xác minh source foundation đã được Product Owner cung cấp và provenance khớp `UPSTREAM_BASELINE.md`. Không dùng minimal `orbit_agent` workspace làm substitute.

```cmd
git rev-parse --show-toplevel
git status --short --branch
git ls-files native
cargo metadata --format-version 1 --no-deps
```

REBUILD-001 đã xác minh full upstream workspace với `native/Cargo.lock`, `native/rust-toolchain.toml` và upstream members. `orbit_core`, `orbit_models`, `orbit_tasks` là các Orbit reconstruction task tiếp theo; chỉ chạy full Orbit application/integration verification sau REBUILD-002/003/004. Nếu foundation upstream thiếu, giữ trạng thái `BLOCKED_PENDING_SOURCE_RESTORATION`.

## Recovery domain verification

Sau khi foundation workspace đầy đủ tại máy cá nhân, mở `D:\projects\orbit_ide\native` và chạy:

```cmd
cargo check -p orbit_agent
cargo test -p orbit_agent
```

Ghi output thực tế cho `RECOVERY-DOMAIN-CHECK` và `RECOVERY-DOMAIN-TEST` trong `docs/architecture/BUILD_VERIFICATION_QUEUE.md`. Không coi source review là compile/test pass và không chạy các lệnh này trên máy công ty.

Hướng dẫn build và verify tại máy cá nhân (DEFERRED_HOME). Không chạy bất kỳ lệnh build nào trên máy công ty.

## 1. Audit phần cứng và hệ điều hành máy nhà

- Kiểm tra Windows version, architecture (x86_64).
- Kiểm tra CPU, RAM, GPU, driver.
- Kiểm tra dung lượng ổ cứng trống (khuyến nghị ≥ 50 GB).
- Không sử dụng thông tin phần cứng máy công ty làm baseline.

## 2. Cài đúng toolchain theo upstream requirements

1. Cài Visual Studio Build Tools (MSVC x64/x86, Windows SDK ≥ 10.0.20348).
2. Cài Rust toolchain `stable-x86_64-pc-windows-msvc` (channel 1.100.0 theo rust-toolchain.toml).
3. Đặt toolchain MSVC làm default host.
4. Bật `LongPathsEnabled = 1` trong registry (yêu cầu administrator).

## 3. Verify MSVC environment

```cmd
where cl.exe
where link.exe
where rc.exe
```

## 4. Verify pinned Rust toolchain

```cmd
rustc --version
cargo --version
rustup default stable-x86_64-pc-windows-msvc
```

## 5. Upstream baseline verification

Mở `d:\projects\orbit_ide\native` và chạy:

```cmd
cargo metadata --format-version 1
```

Kết quả mong đợi: JSON metadata không lỗi, có 256 members (255 upstream + orbit_core).

## 6. Cargo metadata và lockfile validation

```cmd
cargo check --workspace --all-targets
```

Kết quả mong đợi: không lỗi compile. Nếu Cargo.lock cần cập nhật, chạy `cargo generate-lockfile` và ghi lại thay đổi.

## 7. Cargo check orbit_core

```cmd
cargo check -p orbit_core
```

Kết quả mong đợi: không lỗi compile.

## 8. Cargo test orbit_core

```cmd
cargo test -p orbit_core
```

Kết quả mong đợi: tất cả test pass (app_name, zero_cost_lock, account_not_required, auto_update_disabled, upstream_revision, environment_is_personal_use).

## 9. Native application build

```cmd
cargo build --release -p zed
```

Kết quả mong đợi: binary `zed.exe` (hoặc orbit.exe sau khi rebrand) sinh ra.

## 10. Application data isolation verification

Xác nhận Orbit không ghi đè dữ liệu/settings/credentials của Zed:
- Settings directory khác với Zed (`%APPDATA%\Orbit` vs `%APPDATA%\Zed`).
- Data directory khác với Zed (`%LOCALAPPDATA%\Orbit` vs `%LOCALAPPDATA%\Zed`).
- Credential namespace khác với Zed.
- Database location khác với Zed (`%LOCALAPPDATA%\Orbit\db`).

## 10-A. First-launch data isolation check

Khi chạy binary lần đầu:
- Xác nhận thư mục `%APPDATA%\Orbit` được tạo.
- Xác nhận thư mục `%APPDATA%\Zed` KHÔNG bị ghi đè hoặc sửa đổi.
- Xác nhận log file tên là `Orbit.log` không phải `Zed.log`.

## 11. Outbound network policy verification

Xác nhận không có kết nối outbound không mong muốn tại launch lần đầu:
- Không yêu cầu account login.
- Không khởi tạo cloud services.
- Không gửi telemetry ra ngoài.
- Không gửi crash reports.
- Không kiểm tra auto update.
- Không kết nối hosted AI services.

## 12. First launch

Chạy binary native lần đầu, xác nhận cửa sổOrbit mở thành công mà không lỗi khởi tạo.

## 13. Editor/workspace smoke test

Mở một file code, xác nhận editor hiển thị, workspace có thể load/lưu.

## 14. Trạng thái verification

Tất cả verification trên có trạng thái `DEFERRED_HOME` cho đến khi chạy tại máy cá nhân.
