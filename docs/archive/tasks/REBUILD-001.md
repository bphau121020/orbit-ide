# REBUILD-001 — Native Foundation Reconstruction & Verified Workspace

## Mục tiêu

Rebuild full Zed-based native foundation từ official upstream tag `v1.31.0`, tích hợp `orbit_agent` hiện có và xác minh workspace/targeted recovery checks mà không tái triển khai `orbit_core`, `orbit_models` hoặc `orbit_tasks`.

## Nguồn được phê duyệt

- Repository: `https://github.com/zed-industries/zed.git`.
- Tag: `v1.31.0`.
- Revision: `d62d34e7670e83f6972ce583a54530bab66e8d9e`.
- Architecture: Option B — rebuild foundation.

## Phạm vi

- Audit home environment, disk/toolchain và current workspace.
- Clone pinned upstream vào staging riêng, không ghi đè native trực tiếp.
- Reconstruct full workspace, giữ nguyên upstream source/assets/licenses/config.
- Tích hợp `orbit_agent` bằng manifest changes tối thiểu.
- Đăng ký workspace member; không thêm business dependency.
- Review Cargo.lock changes, source inventory và ignore rules.
- Chạy `cargo metadata`, `cargo check/test -p orbit_agent`, targeted fmt/clippy.

## Ngoài phạm vi

- Full Zed application build, native runtime, first launch hoặc data isolation.
- Tạo `orbit_core`, `orbit_models`, `orbit_tasks`.
- Provider API, credentials, UI/prototype, architecture redesign hoặc third-party dependency mới.
- Commit, push, deploy hoặc bắt đầu REBUILD-002.

## Verification boundary

`orbit_agent` đã compile/test trong full reconstructed workspace với pinned Rust 1.100.0 GNU. Điều này xác minh workspace integration boundary và recovery crate, không phải full application production readiness.
