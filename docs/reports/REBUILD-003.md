# REBUILD-003 Report

## Status

Implementation: COMPLETE

Workspace Validation: PASS

Compilation: PASS

Tests: PASS

Formatting: PASS

Clippy: PASS

Static Review: PASS

Existing Domain Regression: PASS

Native Runtime: NOT_RUN

Overall: PASS

## Summary

Đã reconstructed `orbit_tasks` trong full pinned workspace. Task engine là synchronous, deterministic, bounded và caller-driven; invariant một active execution slot trong mỗi `SequentialScheduler` được giữ qua running, approval wait, quota wait, paused, cancellation pending và outcome reconciliation.

Historical `TASK-DOMAIN-001` được giữ nguyên. Source hiện tại là reconstructed implementation theo approved specification, không tuyên bố identical với historical source.

## Crate Structure

- `src/orbit_tasks.rs`: public module boundary và re-export.
- `src/task.rs`: typed identities, metadata, private lifecycle state, transitions, attempt history và typed errors.
- `src/queue.rs`: bounded task storage, dependency graph, eligibility, queue operations, tokens và read projection.
- `src/scheduler.rs`: single active slot, attempt coordination, waiting signals, cancellation và reconciliation.
- `tests/task_tests.rs`: 14 synthetic behavior tests.

Crate chỉ dùng Rust standard library; không có Orbit/upstream/third-party dependency.

## Task Domain Model

`TaskSpec` tạo task với `TaskId`, `ProjectId`, title, instructions, priority, dependencies và opaque session/checkpoint references. Lifecycle-critical fields không được expose mutable qua public API. `TaskSnapshot` chỉ là projection copy.

Execution attempt dùng composite `ExecutionAttemptId { task_id, sequence }`; sequence checked và bounded attempt history không silently evict active/unknown evidence.

## Lifecycle & Transition Matrix

Initial task ở `Backlog`, tự chuyển `Ready` khi dependencies completed. Start chỉ từ `Ready`. Running có thể pause, chờ approval/quota, complete, fail hoặc request cancellation. Pause/resume giữ attempt. Failed/Cancelled chỉ retry explicit; retry đưa task về Ready/Backlog và không tạo attempt cho tới lần start tiếp theo. Terminal state không tự quay lại Running.

Mọi operation không hợp lệ trả `TaskError`; completion/failure/cancellation/reconciliation kiểm tra task và attempt hiện tại.

## Dependency Management

Queue reject missing, self, duplicate và direct/transitive cycle. Cycle detection dùng iterative traversal trên `BTreeMap/BTreeSet`; không recursion không giới hạn. Task chỉ eligible khi mọi direct dependencies `Completed`; failed/cancelled dependency trả blocked reason và không được coi là satisfied.

## Sequential Scheduler

`SequentialScheduler` sở hữu `TaskQueue` và một `active` attempt duy nhất. Selection order là Ready/eligible, priority cao hơn, queue order nhỏ hơn và `TaskId` nhỏ hơn. Không random, worker, timer, polling hoặc process-wide global lock.

## Execution Attempt Coordination

Pause/resume không tạo attempt mới. Retry tạo sequence mới. Public attempt operations kiểm tra active attempt; stale attempt events bị reject. Attempt history có capacity caller-configured.

## Approval & Quota Waiting

Approval và quota wait trả `SignalToken` bind với task, attempt, kind và generation. Signal stale, mismatched kind hoặc mismatched attempt bị reject. Quota wait chỉ nhận explicit `quota_revalidated`; task engine không duplicate model eligibility và không gọi provider API.

## Cancellation & Reconciliation Safety

Cancellation request chỉ đánh dấu pending và giữ active slot. Confirmation bind với cancellation generation mới chuyển task sang `Cancelled` và release slot. Completion đến trước confirmation được giữ là terminal completion; cancellation token cũ sau đó bị reject.

Unknown outcome chuyển task sang `Paused` với `ReconciliationStatus::Pending`, giữ active slot và chặn normal completion/failure. `Unresolved` không thay đổi slot; completed/failed/cancelled reconciliation bind đúng token mới release slot. Không auto-replay, rollback hoặc exactly-once claim.

## Checkpoint & Recovery Boundary

Task engine chỉ lưu opaque `SessionRef` và `CheckpointRef`, không full conversation/source/private reasoning/credential. Không tích hợp `orbit_agent` và không duplicate recovery decision engine. Mapping với recovery boundary thuộc `REBUILD-004`.

## Queue Read Model

`QueueReadModel` cung cấp task identity/title, priority/order, lifecycle state, dependency counts, blocked reason, typed available actions, active indicator, wait reason, cancellation pending, reconciliation required và counts theo state. Không có UI string, localization hay fake progress.

## Memory Bounds & Retention

Task count và attempt history đều có capacity. Task/dependency records không tự evict. Active/unknown attempt evidence không bị silently evict khi attempt history đầy; operation trả `CapacityExceeded`. Không có global mutable state hoặc event bus.

## Compilation Results

Đã chạy pinned toolchain:

```text
cargo +1.100.0-x86_64-pc-windows-gnu metadata --format-version 1 --no-deps --locked
cargo +1.100.0-x86_64-pc-windows-gnu check -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked
```

Metadata nhận diện bốn Orbit crates; check exit 0.

## Test Results by Crate

- `orbit_core`: 4 tests pass.
- `orbit_models`: 17 tests pass.
- `orbit_tasks`: 14 task behavior tests pass, 0 failed.
- `orbit_agent`: 8 recovery regression tests pass.
- Tổng baseline sau REBUILD-003: 43 behavior/unit tests pass.

## Invariant Coverage Matrix

| Invariant | Evidence |
| :--- | :--- |
| Single active slot | Approval/quota/pause and cancellation tests reject `start_next` while active |
| Deterministic selection | Priority/order/tie-break test |
| Dependency safety | Missing/self/duplicate/cycle/deep graph and failure blocking tests |
| Stale event rejection | Stale signal, stale attempt and stale reconciliation tests |
| Cancellation safety | Pending retains slot; confirmation releases; completion-before-confirmation wins |
| Unknown outcome safety | Unresolved reconciliation retains slot; verified outcome releases |
| Retry semantics | Explicit retry creates a new attempt and preserves bounded history |
| Read model fidelity | Actions, blocked reason, counts and active indicator test |
| Capacity safety | Duplicate/task capacity and bounded attempt behavior |

## Formatting & Clippy

```text
cargo +1.100.0-x86_64-pc-windows-gnu fmt -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -- --check
cargo +1.100.0-x86_64-pc-windows-gnu clippy -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --all-targets --locked
```

Both exit 0.

## Compiler & Logic Fixes

- Sửa borrow overlap khi kiểm tra cycle trước khi mutate dependency set.
- Dùng checked attempt sequence và không dùng `unwrap/expect` trong production source.
- Giữ active/unknown attempt evidence khi attempt history capacity đầy.
- Tách stale approval/quota/cancellation/reconciliation token bằng task/attempt/generation binding.
- Chạy targeted compile/test trước consolidated verification.

## Cargo.lock Changes

`native/Cargo.lock` được Cargo cập nhật để thêm package `orbit_tasks`; không thêm third-party dependency và không chạy update unrelated. Hash sau verification: `42193b2a537e7510e9af4a4421ec9f6037913a69db7688c1f313c481dbefe94a`.

## Source Integrity

- Pinned upstream revision vẫn là `d62d34e7670e83f6972ce583a54530bab66e8d9e`.
- `orbit_core`, `orbit_models`, `orbit_agent` production source không bị sửa trong task này.
- Không tạo `orbit_ai`, `orbit_store`, `orbit_ui`, provider adapter, network, persistence hoặc native runtime.
- `git diff --check` pass và source mới không bị ignore.

## REBUILD-002 Verification Debt

Các debt AI/domain đã ghi trong `BUILD_VERIFICATION_QUEUE.md` vẫn giữ nguyên và được chuyển cho integration/runtime milestones; task này không sửa `orbit_models`.

## Changed Files

Source:

- `native/Cargo.toml`
- `native/Cargo.lock`
- `native/crates/orbit_tasks/Cargo.toml`
- `native/crates/orbit_tasks/src/orbit_tasks.rs`
- `native/crates/orbit_tasks/src/task.rs`
- `native/crates/orbit_tasks/src/queue.rs`
- `native/crates/orbit_tasks/src/scheduler.rs`
- `native/crates/orbit_tasks/tests/task_tests.rs`

Documentation:

- `docs/tasks/REBUILD-003.md`
- `docs/reports/REBUILD-003.md`
- `docs/STATUS.md`
- `docs/architecture/TASK_QUEUE_SPEC.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/architecture/REBUILD_ROADMAP.md`
- `docs/architecture/SOURCE_INVENTORY.md`
- `docs/design/FEATURE_TRACEABILITY.md`

## Remaining Integration Gaps

- `orbit_agent` chưa dùng trực tiếp task public types.
- Model/router/quota evidence chưa nối vào scheduler; task engine chỉ nhận explicit signal.
- Persistence/restart recovery, UI/GPUI, native runtime và actual coding execution chưa triển khai.

## Risks & Blockers

Không có unresolved critical task-domain bug trong scope. Unknown external execution outcome tiếp tục bị giữ ở reconciliation; đây là behavior an toàn, không phải runtime blocker. Full native application chưa build/run.

## Next Task

`REBUILD-004` — Recovery & Domain Integration.
