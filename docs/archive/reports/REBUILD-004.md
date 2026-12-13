# REBUILD-004 Report

## Status

Implementation: COMPLETE

Workspace Validation: PASS

Compilation: PASS

Existing Regression: PASS

Cross-Crate Integration Tests: PASS

Zero Cost Lock Integration: PASS

Sequential Slot Safety: PASS

Recovery Safety: PASS

Verification Debt: RESOLVED (critical domain invariants)

Formatting: PASS

Clippy: PASS

Static Review: PASS

Native Application Build: NOT_RUN

Provider Runtime: NOT_RUN

Native Runtime: NOT_RUN

Overall: PASS

## Summary

REBUILD-004 hoàn tất integration domain foundation. `orbit_agent` là lớp điều phối cuối, dùng public API thật của `orbit_models` và `orbit_tasks`, không tạo crate mới, dependency cycle hoặc third-party dependency.

## Shared Identity Changes

Checkpoint/journal đã dùng `orbit_tasks::TaskId`, `ExecutionAttemptId` và `SessionRef`. Logical task, task execution attempt, logical model request, network attempt và tool action vẫn được phân biệt. Model switch giữ nguyên task/attempt; network retry tăng `NetworkAttemptId`.

## Dependency Direction

`orbit_core` là policy foundation; `orbit_models` sở hữu model eligibility/routing; `orbit_tasks` sở hữu lifecycle/scheduler; `orbit_agent` sở hữu recovery coordination. Không có models/tasks -> agent và không có cycle.

## Model Routing Integration

`DomainCoordinator` gọi `ModelRegistry::route` trực tiếp. Recovery sequence truyền `excluded_models` vào routing boundary; không nhân đôi hard-filter eligibility trong agent. Routing giữ access, terms, availability, cost/freshness, capability, context/output, quota, rate-limit và metadata freshness.

## Zero Cost Lock Integration

Agent lấy default từ `orbit_core::LocalFirstPolicy` và ép route qua policy đó. Paid, unknown, potential overage và stale cost evidence không được chọn; covered entitlement chỉ qua model eligibility evidence hiện có. Preferred model không bypass policy.

## Recovery Decision Integration

`DomainCoordinator::evaluate_recovery` kiểm tra binding hiện hành, checkpoint, journal, cancellation, reconciliation và failure safety trước khi xét route. Không có eligible model trả wait/no-safe decision; không fabricated fallback và không provider request.

## Retry & Failover Budget

`RecoveryBudget` có consume methods explicit. Evaluation thuần không consume. `accept_transition` revalidate route và binding trước khi consume; retry giữ model, failover loại model trước trong cùng sequence. Budget exhaustion trả terminal safe decision.

## Task Scheduler Coordination

Agent chỉ gọi `SequentialScheduler` public API. Waiting quota/approval, paused, cancellation pending và outcome reconciliation giữ active slot. Chỉ scheduler terminal transition hợp lệ mới release slot.

## Quota & Approval Coordination

Quota resume yêu cầu current task/attempt, token generation, fresh route evidence, checkpoint, không cancellation pending và không unresolved journal. Stale signal bị scheduler reject; retry-after không tự resume.

## Cancellation & Reconciliation Safety

Cancellation requested không được coi là stopped. Unknown/partial outcome giữ recovery ở reconciliation; approval không xác nhận side effect. Completion/cancellation race giao cho scheduler transition rules.

## Checkpoint & Tool Journal Safety

Checkpoint validate identity, action sets, context budget và recovery safety. Journal giữ typed effect/status, monotonic sequence, bounded capacity và không replay confirmed mutation hoặc unknown action.

## Context Handoff

Existing `ContextHandoff` giữ objective, confirmed steps, remaining work, relevant files, constraints, tool outcomes, unresolved issues và checkpoint identity; không chứa credentials, full repository, full tool output hoặc private reasoning.

## Coordination Atomicity

Route, binding, scheduler state và budget được validate trước mutation ở các transition boundary. Coordination failure trong test không consume budget và không đổi binding. Đây là domain ordering safety, không tuyên bố distributed transaction.

## REBUILD-002 Verification Debt

Critical invariants được regression coverage: conservative TPS evidence, covered entitlement evidence, unknown quota không bypass stale exhaustion, deterministic benchmark-aware routing, late usage visibility và active-attempt safety. Không broad refactor models.

## REBUILD-003 Verification Debt

Critical invariants được coverage: bounded attempt history, single slot, dependency unlock/revalidation, stale signal generation, cancellation/completion ordering, unknown outcome retention và capacity không làm mất unresolved evidence. Input payload size limits vẫn là future boundary validation.

## Cross-Crate Integration Scenarios

`domain_integration_tests.rs` có 28 behavior tests: start/slot, actual routing, quota waits, model switch identity, network attempt identity, Zero Cost Lock, stale evidence/signals, approval/cancellation, journal/reconciliation, checkpoint mismatch, stale decisions, budgets, exclusion, atomicity, completion/dependency, restart durability gate, capacity retention và end-to-end recovery.

## Invariant Coverage Matrix

| Invariant | Evidence |
| :--- | :--- |
| Actual model eligibility | 28 integration tests + `orbit_models` routing tests |
| Zero Cost Lock | paid/unknown/stale/overage and entitlement tests |
| Shared task/attempt identity | checkpoint, switch and stale-binding tests |
| Single active slot | scheduler and domain wait/terminal tests |
| Unknown/partial outcome safety | journal/reconciliation tests |
| Bounded retry/failover | budget exhaustion and pure evaluation tests |
| Dependency sequencing | dependent task test |

## Compilation Results

Exact pinned commands succeeded:

```text
cargo +1.100.0-x86_64-pc-windows-gnu metadata --format-version 1 --no-deps --locked
cargo +1.100.0-x86_64-pc-windows-gnu check -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked
cargo +1.100.0-x86_64-pc-windows-gnu test -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked
cargo +1.100.0-x86_64-pc-windows-gnu fmt -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -- --check
cargo +1.100.0-x86_64-pc-windows-gnu clippy -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --all-targets --locked
```

Exit codes/timing: metadata 0/0.47s; check 0/1.28s; test 0/1.57s; fmt 0/0.63s; clippy 0/1.32s.

## Test Results by Crate

| Crate | Tests | Failed | Ignored | Doc tests |
| :--- | ---: | ---: | ---: | ---: |
| orbit_core | 4 | 0 | 0 | 0 |
| orbit_models | 17 | 0 | 0 | 0 |
| orbit_tasks | 14 | 0 | 0 | 0 |
| orbit_agent existing | 8 | 0 | 0 | 0 |
| orbit_agent integration | 28 | 0 | 0 | 0 |
| Total behavioral tests | 71 | 0 | 0 | 0 |

The behavioral test total is 71: 4 + 17 + 14 + 8 + 28.

## Formatting & Clippy

Targeted formatting check and clippy with `--all-targets --locked` both PASS with no warnings.

## Compiler & Logic Fixes

The main integration fixes were shared identity ownership, routing exclusion at the model boundary, explicit budget consumption, active binding validation and quota resume evidence validation.

## Cargo.lock Changes

Only local workspace integration entries changed for `orbit_agent -> orbit_core/orbit_models/orbit_tasks`. Post-change SHA-256: `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`.

## Source Integrity

Pinned upstream tag/revision remains Zed `v1.31.0` / `d62d34e7670e83f6972ce583a54530bab66e8d9e`. No upstream application source, provider adapter, UI source or third-party dependency was added by REBUILD-004.

## Changed Files

- `native/Cargo.toml`
- `native/Cargo.lock`
- `native/crates/orbit_agent/Cargo.toml`
- `native/crates/orbit_agent/src/checkpoint.rs`
- `native/crates/orbit_agent/src/domain.rs`
- `native/crates/orbit_agent/src/orbit_agent.rs`
- `native/crates/orbit_agent/src/recovery.rs`
- `native/crates/orbit_agent/tests/domain_integration_tests.rs`
- `native/crates/orbit_agent/tests/recovery_tests.rs`
- `native/crates/orbit_models/src/registry.rs`
- `native/crates/orbit_models/src/routing.rs`

## Remaining Integration Gaps

Gateway dispatch-time revalidation, durable persistence/restart recovery, provider HTTP runtime, native MSVC build and native application runtime remain unverified by design.

## M0-HOME Readiness

The source-level domain gate is complete. GNU verification does not prove MSVC/Windows SDK compatibility. M0-HOME must verify toolchain readiness, native build prerequisites, Orbit startup isolation, outbound safety and runtime behavior on the home machine.

## Risks & Blockers

No blocker for this source-level task. Native build/runtime and provider runtime are explicitly NOT_RUN.

## Next Task

`M0-HOME-001` — Native Toolchain Readiness.
