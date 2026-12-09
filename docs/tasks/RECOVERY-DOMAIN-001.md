# RECOVERY-DOMAIN-001 — Checkpoint, Failover & Recovery Foundation

## Mục tiêu

Triển khai domain logic Rust độc lập cho checkpoint metadata, tool execution journal, failure classification, failover decision và safe task recovery. Task này là source implementation cuối trước Home Verification Gate.

## Phạm vi

- Tạo workspace Rust tối giản tại `native/` với duy nhất crate `orbit_agent`.
- Định nghĩa typed checkpoint metadata và bounded in-memory checkpoint ledger.
- Định nghĩa typed tool journal, identity binding và transition safety.
- Phân loại failure theo retryability, failover eligibility và recovery safety.
- Đưa ra deterministic recovery decision có Zero Cost Lock, hard eligibility filters và bounded retry/failover budget.
- Chuẩn bị reconciliation evidence, context handoff và restart boundary.
- Chuẩn bị synthetic tests nhưng không chạy Cargo trên máy công ty.

## Ngoài phạm vi

- Provider API, HTTP parsing, network call, credential rotation hoặc quota probing.
- Agent runtime, background retry loop, timer, GPUI, editor/workspace integration.
- Persistence, serialization, filesystem snapshot hoặc durable checkpoint/journal.
- Thay đổi `orbit_core`, `orbit_models` hoặc `orbit_tasks`.

## Invariants

- Checkpoint phân biệt logical task, execution attempt, model request và tool action.
- Unknown outcome không được tự replay, tự xác nhận thành công hoặc giải phóng active task slot.
- File mutation, terminal execution và external side effect được xử lý conservative khi outcome chưa được reconcile.
- Zero Cost Lock chỉ cho phép replacement model đã revalidate và có free cost verification.
- Retry và failover đều có budget hữu hạn; journal và checkpoint ledger có capacity hữu hạn và không silently evict evidence.
- Không lưu private chain-of-thought, credential, full repository hoặc full tool output.

## Verification boundary

Static review được thực hiện trong workspace này. `cargo check -p orbit_agent` và `cargo test -p orbit_agent` được chuyển sang `DEFERRED_HOME` theo `SOURCE_FIRST_BUILD_LATER`.

Do checkout hiện tại không chứa public source của `orbit_core`, `orbit_models` và `orbit_tasks`, crate dùng các typed boundary riêng với identity tương thích về mục đích; việc nối vào public types thật là integration debt cho bước sau, không mở rộng scope task này.
