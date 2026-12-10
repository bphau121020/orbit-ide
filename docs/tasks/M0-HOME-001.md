# M0-HOME-001 — Native Toolchain Readiness & Windows Build Environment

## Mục tiêu

Audit môi trường Windows hiện tại cho native build của Orbit IDE, xác minh provenance/source integrity, đối chiếu requirement của Zed v1.31.0 pinned source, kiểm tra MSVC/SDK/Rust bằng probe cô lập và lập build queue cho bước kế tiếp.

## Phạm vi đã thực hiện

- Giữ nguyên source hiện có; không thay đổi production source, không commit, push, deploy hoặc launch application.
- Xác minh `native/` là full upstream workspace có bốn crate Orbit và Cargo.lock đúng SHA-256.
- Audit Windows, CPU, RAM, pagefile, GPU/driver, volume và cache chính.
- Đọc requirement từ `native/docs/src/development/windows.md`, `rust-toolchain.toml`, `Cargo.toml` và `Cargo.lock` pinned.
- Phát hiện VS bằng `vswhere`, khởi tạo Developer Command Prompt process cô lập và kiểm tra MSVC/SDK tools.
- Chạy probe tối thiểu trong `.tmp/M0-HOME-001/probes/`: C/C++ compile-link x64, Windows resource compile và Rust MSVC compile-link.
- Chạy MSVC `cargo metadata --no-deps --locked`; không chạy full native build, application runtime hoặc browser automation.

## Source integrity gate

| Hạng mục | Kết quả |
| :--- | :--- |
| Workspace root | `D:\projects\orbit_ide` |
| Upstream revision | Zed v1.31.0, `d62d34e7670e83f6972ce583a54530bab66e8d9e` |
| Orbit crates | `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent` hiện diện |
| `native/Cargo.lock` SHA-256 | `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868` — PASS |
| Backup/staging | `.tmp/native-minimal-pre-rebuild-01/`, `.tmp/M0-RECOVERY-001-backup-01/` hiện diện |
| Outer Git | branch `main`, working tree đã có thay đổi từ các task trước; không reset/ghi đè |

## Kết quả

Overall: `BLOCKED_PENDING_SYSTEM_PREREQUISITES`.

Đã có MSVC compiler/linker, Windows SDK và Rust MSVC base toolchain đủ để pass probe. Chưa đủ điều kiện acceptance của M0 vì CMake và Spectre libraries chưa được xác minh/cài đặt, đồng thời pinned MSVC toolchain thiếu các component/target được khai báo trong `rust-toolchain.toml`. GNU verification 71 tests của REBUILD-004 vẫn là baseline riêng, không được nâng thành MSVC verification.

## Owner actions trước khi rerun

1. Bổ sung CMake component/tool chính thức và C++ Spectre-mitigated libraries theo pinned Windows guide.
2. Bổ sung component/target cho `1.100.0-x86_64-pc-windows-msvc` bằng rustup, không đổi global default.
3. Đảm bảo build process chạy từ VS Developer Command Prompt x64.
4. Rerun M0-HOME-001, sau đó mới chạy targeted MSVC metadata/check/test/fmt/clippy cho bốn crate Orbit.

## Deliverables

- `docs/reports/M0-HOME-001.md`
- `docs/architecture/NATIVE_TOOLCHAIN_MATRIX.md`
- `docs/architecture/HOME_ENVIRONMENT_AUDIT.md`
- `docs/architecture/HOME_BUILD_GUIDE.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/architecture/SOURCE_INVENTORY.md`
- `docs/STATUS.md`

