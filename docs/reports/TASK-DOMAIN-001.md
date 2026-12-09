# TASK-DOMAIN-001 Report

## Status

Implementation: `COMPLETE`

Static Review: `PASS`

Compilation: `DEFERRED_HOME`

Tests: `DEFERRED_HOME`

Overall: `PARTIAL`

## Summary

Đã tạo crate `orbit_tasks` cho typed task lifecycle, dependency graph, deterministic sequential scheduling, execution attempt coordination, cancellation/reconciliation safety và lightweight queue read model. Crate chỉ dùng Rust standard library, không tích hợp AI Gateway, GPUI, Zed agent, HTTP, database, async runtime hoặc persistence.

## Crate Structure

- `src/task.rs`: identities, task fields, states, typed actions/errors, attempt records và bounded history.
- `src/queue.rs`: task storage, dependency validation, queue order, eligibility và read projection.
- `src/scheduler.rs`: active slot duy nhất, lifecycle coordination, attempt validation, cancellation và reconciliation.
- `tests/task_tests.rs`: synthetic behavior contract.
- Package name trong manifest: `orbit_tasks`.

## Task Domain Model

- Typed `TaskId`, `ProjectId`, `SessionRef`, `CheckpointRef`, `ExecutionAttemptId`.
- Task giữ title, instructions, priority, dependencies, creation/update timestamp, state, failure/waiting reason và optional opaque references.
- Fields execution-critical private với setter/transition API; UI không thể sửa state trực tiếp.
- Không serialization, persistence, API key hoặc private reasoning.

## Lifecycle & Transition Matrix

- Hỗ trợ `Backlog`, `Ready`, `Running`, `WaitingApproval`, `WaitingQuota`, `Paused`, `Failed`, `Completed`, `Cancelled`.
- Transition ngoài matrix trả `TaskError::InvalidTransition` hoặc typed safety error.
- Terminal task không tự chuyển thành running.
- Retry từ failed/cancelled cần explicit policy; attempt mới chỉ sinh khi scheduler start lại.
- Checked attempt sequence và checked queue position counter xử lý overflow.

## Dependency Management

- Reject self, duplicate, missing và circular dependency.
- Deterministic DFS dùng `BTreeMap/BTreeSet`; không graph dependency.
- Transitive eligibility được bảo toàn vì mỗi task chỉ ready khi toàn bộ direct dependency completed.
- Failed/cancelled dependency trả structured blocked reason và không được coi completed.
- Không có delete API nên active task/dependency records không bị xóa hoặc mất reference.

## Sequential Scheduler

- `SequentialScheduler` sở hữu một active slot toàn cục.
- Running, waiting approval/quota và paused đều giữ slot.
- Selection order: dependency eligibility, priority, explicit queue position, stable `TaskId` tie-break.
- Không random, background worker, timer, polling hoặc safe suspension phức tạp.
- Slot chỉ release sau terminal outcome đã xác minh.

## Execution Coordination

- Attempt identity gồm task ID và monotonic sequence.
- Completion/failure/cancellation/reconciliation xác minh đúng active task/attempt.
- Stale attempt event bị reject.
- Pause/resume giữ attempt; retry không xóa bounded outcome history.
- Crate không replay tool call, chạy terminal, sửa project file hoặc gọi model.

## Approval & Quota Waiting

- Running sang waiting approval/quota qua explicit API.
- Chỉ explicit approval/recovery signal đưa task về running.
- Không tự approve, suy diễn quota reset, gửi request hoặc release active slot.

## Cancellation & Recovery Safety

- Cancellation request chỉ đặt `CancellationPending`; state và active slot được giữ.
- Chỉ cancellation confirmation hoặc terminal external outcome xác minh mới release slot.
- Unknown outcome chuyển task sang paused với `OutcomeReconciliation`, giữ attempt/slot và block normal completion/failure path.
- Explicit reconciliation API ghi nhận completed/failed outcome; không tự retry unknown side effect và không cam kết exactly-once.

## Queue Read Model

- Cung cấp task ID/title, priority, state, dependency summary, blocked reason, typed actions, queue position, waiting reason, active task và counts theo state.
- Không UI widget, localization string hoặc progress percentage không có evidence.

## Test Source Prepared

Đã chuẩn bị synthetic tests cho create/duplicate/update, lifecycle valid/invalid, dependency missing/self/duplicate/circular/transitive, failed/cancelled blocking, priority/order/tie-break, single active slot, approval/quota/pause holding, completion/failure release, cancellation requested/confirmed, unknown outcome/reconciliation, retry policy/attempt identity/stale event, pause/resume, opaque references, read model, active mutation rejection, timestamp safety và bounded attempt history.

Không chạy tests và không ghi nhận PASS theo `SOURCE_FIRST_BUILD_LATER`.

## Static Review

- Manifest theo workspace conventions; workspace member/dependency đã đăng ký.
- Crate không có dependency section và không phụ thuộc Orbit/upstream crate nào.
- State fields private; transition API synchronous và typed.
- Cycle detection deterministic; scheduler có một active slot.
- Attempt checks ngăn stale terminal events.
- Cancellation pending và outcome unknown giữ slot an toàn.
- Attempt history bounded; task/dependency records không silently evict.
- Không network, filesystem, async runtime, secret, credential hoặc source side effect.
- Không có source comment mới; không có production `unsafe`, `panic!`, `todo!`, `unimplemented!`, `unwrap` hoặc `expect`.
- Delimiter/static source audit pass; compilation chưa được xác minh.

## Changed Files

Source:

- `native/Cargo.toml`
- `native/crates/orbit_tasks/Cargo.toml`
- `native/crates/orbit_tasks/src/orbit_tasks.rs`
- `native/crates/orbit_tasks/src/task.rs`
- `native/crates/orbit_tasks/src/queue.rs`
- `native/crates/orbit_tasks/src/scheduler.rs`
- `native/crates/orbit_tasks/tests/task_tests.rs`

Documentation:

- `docs/tasks/TASK-DOMAIN-001.md`
- `docs/reports/TASK-DOMAIN-001.md`
- `docs/STATUS.md`
- `docs/architecture/TASK_QUEUE_SPEC.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/design/FEATURE_TRACEABILITY.md`

## Unverified Assumptions

- Rust compiler/lints có thể yêu cầu chỉnh syntax, visibility hoặc borrow details sau home verification.
- Future agent/recovery integration phải map external execution evidence vào completion, cancellation và reconciliation API đúng semantics.
- Persistence/restart recovery chưa triển khai; opaque references chỉ là domain boundary.

## Risks & Blockers

- Compilation/tests chưa chạy tại máy công ty.
- Không có runtime evidence cho integration với agent, tools, persistence hoặc UI.
- Unknown side effect cần caller/user reconciliation; domain crate không thể tự xác minh external state.

## Home Verification

```text
cargo check -p orbit_tasks
cargo test -p orbit_tasks
```

Package name đã xác minh từ `native/crates/orbit_tasks/Cargo.toml` là `orbit_tasks`.

## Next Task

Dừng để Product Owner review.