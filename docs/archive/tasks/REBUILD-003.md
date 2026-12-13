# ORBIT IDE — TASK REBUILD-003

## Sequential Task Engine Reconstruction

## Phạm vi

Task này tái triển khai sequential task engine theo approved specification trong full workspace đã được reconstructed ở `REBUILD-001` và domain layer đã verify ở `REBUILD-002`.

Chỉ tạo `native/crates/orbit_tasks/`. Không sửa `orbit_core`, `orbit_models`, `orbit_agent` hoặc Zed upstream.

## Contract đã triển khai

- Typed task/project/session/checkpoint/attempt identities và private lifecycle state.
- Chín lifecycle states: `Backlog`, `Ready`, `Running`, `WaitingApproval`, `WaitingQuota`, `Paused`, `Failed`, `Completed`, `Cancelled`.
- Validated queue operations, duplicate/capacity handling, editable metadata restrictions và bounded attempt history.
- Dependency validation cho missing, self, duplicate, direct/transitive cycle; iterative traversal, không recursion không giới hạn.
- Deterministic selection: eligibility, priority, explicit queue order, stable `TaskId` tie-break.
- Scheduler caller-driven với tối đa một active execution slot trong mỗi instance.
- Approval/quota tokens có attempt và generation; stale/mismatched signals bị reject.
- Pause/resume giữ attempt; retry explicit và tạo attempt mới khi start lại.
- Cancellation pending không release slot; confirmation hoặc verified terminal outcome mới release.
- Unknown outcome chuyển sang reconciliation pending; unresolved không release slot và không auto-replay.
- Queue read model có state counts, dependency/block reason, typed actions, active indicator và wait/reconciliation flags.

## Boundary

Crate không thực thi coding task, agent/tool action, provider API, network, persistence, GPUI, async runtime hoặc background polling. Checkpoint/session chỉ là opaque references. Integration với `orbit_agent` và model/router thuộc `REBUILD-004`.

## Verification policy

Pinned toolchain:

```text
cargo +1.100.0-x86_64-pc-windows-gnu
```

Final verification target `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent`; không full Zed build và không native runtime.
