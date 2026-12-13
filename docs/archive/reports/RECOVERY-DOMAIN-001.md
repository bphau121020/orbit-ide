# RECOVERY-DOMAIN-001 Report

## Status

Implementation: COMPLETE

Static Review: PASS

Compilation: DEFERRED_HOME

Tests: DEFERRED_HOME

Overall: PARTIAL

## Summary

Đã triển khai recovery domain độc lập trong crate `orbit_agent`, không tích hợp provider API, agent runtime, GPUI hoặc persistence. Source có typed checkpoint metadata, bounded tool journal, failure classification, deterministic recovery decisions, reconciliation boundary và context handoff.

Checkout hiện tại không chứa source `orbit_core`, `orbit_models` hoặc `orbit_tasks`. Vì vậy task tạo workspace tối giản chỉ với `orbit_agent`, không giả lập hoặc sửa các crate bị thiếu. Việc nối public types thật là integration gap cần xử lý sau khi foundation workspace được khôi phục.

## Crate Structure

- `native/Cargo.toml`: workspace tối giản, chỉ member `crates/orbit_agent`.
- `native/crates/orbit_agent/Cargo.toml`: crate library không có third-party dependency.
- `src/orbit_agent.rs`: module và public re-export boundary.
- `src/checkpoint.rs`: identity types, metadata, validation và bounded ledger.
- `src/journal.rs`: typed tool action journal và transition validation.
- `src/failure.rs`: failure categories và recovery classification.
- `src/recovery.rs`: routing boundary, budget, reconciliation, decision engine và handoff.
- `tests/recovery_tests.rs`: synthetic tests cho các invariant chính; chưa chạy.

## Checkpoint Domain

Checkpoint phân biệt `CheckpointId`, `LogicalTaskId`, `ExecutionAttemptId`, `SessionRef`, `ModelRequestRef` và `ActionId`. Metadata bao gồm sequence, creation timestamp, completed/pending actions, objective, structured progress, relevant file/symbol references, context budget và recovery safety state.

Validation chặn identity rỗng, objective rỗng, context budget không hợp lệ, duplicate action, action vừa completed vừa pending và trạng thái recovery invalid. `CheckpointLedger` có capacity hữu hạn và trả typed error khi đầy, không silently evict checkpoint.

## Tool Execution Journal

Journal ghi nhận `Planned`, `Started`, `ConfirmedSuccess`, `ConfirmedFailure`, `Cancelled` và `OutcomeUnknown`, cùng effect classification `ReadOnly`, `FileMutation`, `TerminalExecution`, `ExternalSideEffect` và `UnknownEffect`.

Action bị bind với task/attempt identity, sequence tăng đơn điệu, transition sai bị reject. Unknown outcome và khả năng partial side effect được giữ lại làm evidence; không có cơ chế auto replay hoặc rollback.

## Failure Classification

Đã định nghĩa đủ các failure category trong task và tách riêng `Retryability`, `FailoverEligibility`, `RecoverySafety`. Authentication/authorization và user cancellation bị chặn; timeout/network/unknown provider yêu cầu reconciliation; rate/quota/provider/model failure chỉ được retry/failover theo policy và budget.

## Recovery Decision Engine

`decide_recovery` là pure deterministic function. Engine kiểm tra identity, cancellation, unresolved journal, partial mutation, recovery safety, checkpoint presence, failure category và budget trước khi trả typed decision.

Các decision gồm retry current model, switch model, wait quota/provider/user, require reconciliation/checkpoint preparation, cancel, fail hoặc no safe recovery. Engine không gửi request, không chạy tool, không sửa task state và không tạo background loop.

## Retry & Failover Policy

`RecoveryBudget` giới hạn độc lập số retry và failover, đồng thời duy trì tập model bị loại khỏi logical recovery sequence. Model replacement phải được revalidate, available, không bị exclude và vượt qua Zero Cost Lock khi policy bật.

Không hardcode provider-specific retry value, không dùng timer/wall-clock elapsed measurement và không rotate credential/account để vượt quota. `retry_after` chỉ là metadata `Duration` trong failure classification.

## Reconciliation Safety

`ReconciliationEvidence` bind với action/task/attempt identity và phân biệt completed, no side effect, partial side effect và cancelled. Unresolved action hoặc partial mutation chưa có evidence trả `RequireOutcomeReconciliation`; partial side effect sau reconcile trả `WaitForUser`.

Stale checkpoint/reconciliation không được chấp nhận. Pending cancellation giữ recovery ở `WaitForUser`; confirmed cancellation trả `CancelTask`.

## Task Engine Integration Boundary

Crate không sửa hoặc duplicate state machine của `orbit_tasks` vì source public hiện không có trong checkout. Boundary giữ riêng logical task, execution attempt, model routing và tool action identity. Model switch chỉ là recovery decision, không tự tạo logical task mới và không tự giải phóng active task slot.

## Context Handoff

`ContextHandoff` tạo structured handoff từ checkpoint gồm objective, confirmed completed steps, remaining work, relevant files/symbols, constraints, tool outcomes và unresolved issues. Handoff không chứa chain-of-thought, credentials, full repository hoặc full tool output và không gọi model để tóm tắt.

## Restart Recovery Boundary

Implementation chỉ giữ dữ liệu trong memory. Không có serialization, disk/database persistence hoặc filesystem recovery. Checkpoint in-memory không được xem là durable sau crash; future store layer phải xác nhận durability trước khi cho phép resume.

## Memory Bounds

Checkpoint ledger và tool journal đều dùng capacity bắt buộc, từ chối insert khi đầy và không silently evict evidence. Không có global mutable state, background polling hoặc unbounded history trong domain source.

## Test Source Prepared

`native/crates/orbit_agent/tests/recovery_tests.rs` đã chuẩn bị synthetic coverage cho bounded checkpoint ledger, stale identity, unknown tool outcome, free-model failover, reconciliation gate, pending cancellation, Zero Cost Lock và non-retryable authentication failure.

## Static Review

Đã rà soát manifest và source bằng text inspection. Kết quả: chỉ dùng Rust standard library, không có provider/network/persistence/GPUI dependency, không có `unsafe`, `todo!`, `unimplemented!` hoặc production `unwrap/expect`, journal/checkpoint có bound, và recovery engine không có side-effect API.

Không chạy `cargo metadata`, `cargo check`, `cargo test`, `cargo build` hoặc browser automation theo `SOURCE_FIRST_BUILD_LATER`.

## Changed Files

- `native/Cargo.toml`
- `native/crates/orbit_agent/Cargo.toml`
- `native/crates/orbit_agent/src/orbit_agent.rs`
- `native/crates/orbit_agent/src/checkpoint.rs`
- `native/crates/orbit_agent/src/journal.rs`
- `native/crates/orbit_agent/src/failure.rs`
- `native/crates/orbit_agent/src/recovery.rs`
- `native/crates/orbit_agent/tests/recovery_tests.rs`
- `docs/tasks/RECOVERY-DOMAIN-001.md`
- `docs/reports/RECOVERY-DOMAIN-001.md`
- `docs/architecture/AGENT_RUNTIME_SPEC.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/architecture/HOME_BUILD_GUIDE.md`
- `docs/design/FEATURE_TRACEABILITY.md`
- `docs/STATUS.md`

## Integration Gaps

- `native/` không tồn tại trước task và hiện chỉ có workspace tối giản do checkout thiếu source foundation.
- Chưa thể tái sử dụng public types thật của `orbit_core`, `orbit_models`, `orbit_tasks`.
- Chưa có adapter chuyển routing outcome thật vào `RoutingContext`.
- Chưa có future persistence layer cho durable checkpoint/journal.

## Risks & Blockers

- Compilation và tests chưa được xác minh trên máy công ty; phải chạy tại `DEFERRED_HOME`.
- Việc tích hợp vào workspace đầy đủ có thể cần điều chỉnh type boundary sau khi public APIs thật được khôi phục.
- Không được coi task đã runtime-verified hoặc production-ready trước Home Verification Gate.

## Consolidated Home Verification

Tại `D:\projects\orbit_ide\native` trên máy cá nhân:

```text
cargo check -p orbit_agent
cargo test -p orbit_agent
```

Ghi kết quả thực tế vào build queue và status sau khi chạy. Không tạo hoặc cam kết `Cargo.lock` trong task này.

## Next Task

`M0-HOME — Foundation & Domain Verification`.

Dừng để Product Owner review; không tự động bắt đầu task tiếp theo.

## Restrictions

- Không sửa upstream Zed application.
- Không sửa `orbit_core`, `orbit_models` hoặc `orbit_tasks`.
- Không tạo thêm crate ngoài `orbit_agent`.
- Không triển khai full agent runtime.
- Không triển khai HTTP adapters.
- Không gọi API.
- Không yêu cầu credentials.
- Không thực thi tool hoặc terminal action thông qua recovery engine.
- Không persistence.
- Không tích hợp GPUI.
