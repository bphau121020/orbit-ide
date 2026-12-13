# REBUILD-004 — Recovery & Domain Integration

## Phạm vi

Tích hợp bốn Orbit domain crates ở boundary public API. Không triển khai provider HTTP, actual coding execution, persistence, background polling, native UI hoặc native application build.

## Kết quả thực hiện

- `orbit_agent` phụ thuộc một chiều vào `orbit_core`, `orbit_models`, `orbit_tasks`.
- Checkpoint/journal dùng `orbit_tasks::TaskId`, `ExecutionAttemptId` và `SessionRef`; `CheckpointId`, `ModelRequestRef`, `ActionId` vẫn là identity riêng.
- `ModelRegistry::route` là eligibility boundary duy nhất; thêm `excluded_models` cho recovery sequence và giữ composite `ModelKey`.
- `DomainCoordinator` bind task/attempt/network-attempt, điều phối scheduler thật, quota/approval/cancellation/reconciliation và terminal transition.
- Retry/failover budget chỉ consume khi transition được accept; pure evaluation không consume.
- Zero Cost Lock lấy policy từ `orbit_core` và hard filters từ `orbit_models`.
- Thêm 28 cross-crate integration scenarios tại `orbit_agent/tests/domain_integration_tests.rs`.

## Verification

- Baseline trước thay đổi: 43 tests passed.
- Sau tích hợp: 71 tests passed, 0 failed, 0 ignored; gồm 28 integration scenarios.
- Metadata, check, test, targeted fmt và clippy đều PASS với pinned GNU toolchain.
- Cargo.lock cập nhật cho local workspace dependencies; SHA-256 sau thay đổi: `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`.

## Giới hạn

Native application build/runtime, provider runtime, durable persistence và dispatch-time gateway revalidation chưa chạy trong task này. Không bắt đầu `M0-HOME-001` trong cùng task.
