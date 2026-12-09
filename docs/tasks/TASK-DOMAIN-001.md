# TASK-DOMAIN-001 — Sequential Task Engine

## Objective

Tạo `orbit_tasks` cho typed task lifecycle, dependency graph, deterministic sequential scheduling, execution attempt coordination, cancellation safety và queue read model.

## Scope

- Một crate mới: `native/crates/orbit_tasks/`.
- Chỉ Rust standard library.
- Synchronous domain state do caller điều khiển.
- Không AI Gateway, agent runtime, GPUI, persistence, HTTP hoặc background worker.

## Safety

- Tối đa một active task.
- Waiting approval/quota, pause và unknown outcome giữ active slot.
- Completion/failure/cancellation event phải khớp active attempt.
- Retry tạo attempt mới và giữ bounded outcome history.
- Dependency failed/cancelled không được coi là completed.

## Verification

- Static review tại máy công ty.
- `cargo check -p orbit_tasks` và `cargo test -p orbit_tasks`: `DEFERRED_HOME`.

## Next

Dừng để Product Owner review.