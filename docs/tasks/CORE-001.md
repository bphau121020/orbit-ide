# CORE-001 — Orbit Fork Foundation (M0)

## Objective
Tạo nền tảng source Rust thực sự của Orbit IDE bằng cách sử dụng Zed v1.31.0 làm local fork.

## Approved Decisions
- Architecture: Option A — Fork Zed + Orbit crates
- Rust + GPUI
- Windows desktop
- Local-first, single-user
- Personal Use Only, No Distribution
- Design Freeze v1.3.0 APPROVED
- Compilation và runtime verification DEFERRED_HOME

## Deliverables
Source:
- `native/` — local Zed-based workspace tại `D:\projects\orbit_ide\native`
- `native/crates/orbit_core/` — minimal Orbit crate
- Minimal upstream integration changes (Cargo.toml workspace membership)

Documentation:
- `docs/tasks/CORE-001.md`
- `docs/architecture/UPSTREAM_BASELINE.md`
- `docs/architecture/HOME_BUILD_GUIDE.md`
- `docs/reports/CORE-001.md`

Updates:
- `docs/STATUS.md`
- `docs/DECISIONS.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/architecture/IMPLEMENTATION_ROADMAP.md`
- `docs/design/FEATURE_TRACEABILITY.md`

## Restrictions
- Không tạo toàn bộ 7 Orbit crates.
- Không triển khai Monolith UI.
- Không triển khai AI Gateway.
- Không triển khai provider adapters.
- Không triển khai agent/task queue.
- Không xóa upstream subsystem.
- Không sửa upstream research directory.
- Không sửa prototype.
- Không cài dependency.
- Không cargo build/check/test.
- Không screenshot.
- Không image generation.
- Không tự ý thêm comment source code.
- Không commit, push hoặc deploy.
- Không bắt đầu CORE-002.

## Next Task
M0-HOME — Native Foundation Verification (tại máy cá nhân).
