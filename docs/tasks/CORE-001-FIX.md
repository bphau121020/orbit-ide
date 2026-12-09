# CORE-001-FIX — Foundation Integration & Safety

## Objective
Hoàn thiện các phần implementation còn thiếu của CORE-001: application identity integration, data isolation, local-first enforcement, outbound network inventory, cargo review, static review, first-launch gate.

## Context
- Native workspace: `D:\projects\orbit_ide\native`
- Upstream baseline: Zed v1.31.0 / d62d34e7670e83f6972ce583a54530bab66e8d9e
- Không copy hoặc clone lại upstream.

## Corrections to CORE-001
- orbit_core chưa có application consumer → tích hợp vào `paths` crate (APP_NAME).
- APP_NAME của orbit_core chưa được paths crate sử dụng → sửa `crates/paths/src/paths.rs`.
- LocalFirstPolicy mới là constants, chưa enforce runtime behavior → thêm policy getter functions.
- Cargo.lock chưa verify → ghi rõ DEFERRED_HOME.
- Báo cáo Cargo.toml không đổi mâu thuẫn với việc đã thêm workspace member và dependency → đã sửa trong CORE-001.
- Personal Use Only và No Distribution đã được quyết định (DEC-013), không yêu cầu Product Owner quyết định lại.

## Restrictions
- Không triển khai lại local fork hoặc orbit_core từ đầu.
- Không cài toolchain hoặc dependency.
- Không thay đổi Windows system settings.
- Không cargo build/check/test.
- Không chạy native application.
- Không gọi AI API.
- Không sửa prototype.
- Không sửa upstream research directory.
- Không tạo thêm Orbit crates.
- Không triển khai Monolith UI, AI Gateway, provider adapters, agent/task queue.
- Không xóa upstream subsystem.
- Không sửa upstream research directory.
- Không screenshot.
- Không tự ý thêm comment source code.
- Không commit, push hoặc deploy.
- Không bắt đầu CORE-002.

## Next Task
M0-HOME — Native Foundation Verification (tại máy cá nhân).
