# HOME_ENVIRONMENT_AUDIT — REBUILD-001

## M0-HOME-001 current audit — 2026-12-09

This section is the current environment authority. The REBUILD-001 section below is historical and is preserved unchanged.

| Hạng mục | Kết quả hiện tại |
| :--- | :--- |
| OS | Windows 11 IoT Enterprise LTSC, build 26100, x64 |
| CPU | AMD Ryzen 7 4800H, 8 cores / 16 logical processors |
| RAM | 15.42 GiB visible; 3.64 GiB free at final snapshot |
| Pagefile | `C:\pagefile.sys`, 10,023 MB allocated; 2,280 MB current; 2,295 MB peak |
| GPU | NVIDIA GTX 1650 Ti driver 32.0.15.5597; AMD Radeon driver 31.0.21925.1001; MuMuPlayer virtual adapter |
| C: | 150 GiB total; 9.38 GiB free |
| D: | 223.6 GiB total; 157.1 GiB free |
| E: | 326.4 GiB total; 114.7 GiB free |
| Cargo registry | ~1.03 GiB |
| Pinned GNU toolchain | ~2.13 GiB |
| Pinned MSVC toolchain | ~597 MiB |
| Commit counter | Unavailable; not inferred |

### Current toolchain state

- VS 2022 Community 17.14.45, MSVC 14.44.35207 và Windows SDK 10.0.26100.0 được phát hiện bằng `vswhere`/installer metadata và filesystem metadata.
- `VsDevCmd.bat -arch=x64 -host_arch=x64` khởi tạo thành công; `cl`, `link`, `lib`, `rc`, `mt` chạy được.
- CMake/Ninja không hiện diện trong PATH hoặc VS integrated CMake directory.
- MSVC Rust 1.100.0 chỉ có cargo/std/rustc và target host; thiếu `rustfmt`, `clippy`, `rust-analyzer`, `rust-src` cùng các targets declared trong pinned file.
- `LongPathsEnabled=1` đã được inspect; Git `core.longpaths` không được đặt rõ. Không thay đổi registry hoặc global Git config.

### Current M0 gate

Probe C/C++ compile-link, resource compile, Rust MSVC compile-link và MSVC cargo metadata đều PASS. M0 overall vẫn là `BLOCKED_PENDING_SYSTEM_PREREQUISITES` vì CMake, Spectre libraries và MSVC Rust components/targets chưa đủ. Không chạy full native build hoặc application runtime.

## Host

| Hạng mục | Kết quả |
| :--- | :--- |
| OS | Windows 11 IoT Enterprise S, build 26100, x64 |
| CPU | AMD Ryzen 7 4800H, 8 physical / 16 logical cores |
| GPU | NVIDIA GeForce GTX 1650 Ti; AMD Radeon(TM) Graphics; MuMuPlayer Virtual Display Adapter |
| Project drive | `D:` |
| D: capacity | 240,055,742,464 bytes |
| D: free before rebuild | 167,592,312,832 bytes |
| Rust active before install | `stable-x86_64-pc-windows-gnu`, rustc/cargo 1.100.1 |
| Rust pinned | `1.100.0-x86_64-pc-windows-gnu`, installed project-locally |

## Toolchain

- `rustc 1.100.0 (0ef1bc386 2026-11-09)` pinned check/test path: PASS.
- `cargo 1.100.0` pinned path: PASS for targeted commands.
- `stable-x86_64-pc-windows-msvc` toolchain is installed.
- `x86_64-pc-windows-gnu` target is installed.
- `rustfmt` and `clippy` components are installed for pinned GNU toolchain; targeted checks PASS.
- `cl`/`link`/`rc`/`cmake`/`ninja` were not available through the inspected command path; full native application build was intentionally not run.
- No global default toolchain was changed; `stable-x86_64-pc-windows-gnu` remains the pre-existing default.

## Build boundary

The host is sufficient for pinned `orbit_agent` workspace verification. Full Zed application build prerequisites and runtime behavior remain outside REBUILD-001 and require a separate M0-HOME gate.
