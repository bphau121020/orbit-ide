# REBUILD-002 Report

## Status

Implementation: COMPLETE

Workspace Validation: PASS

Compilation: PASS

Tests: PASS

Formatting: PASS

Clippy: PASS

Static Review: PASS

Recovery Regression: PASS

Provider Runtime: NOT_RUN

Native Application Runtime: NOT_RUN

Overall: PASS

## Summary

Đã reconstructed `orbit_core` và `orbit_models` trong full Zed v1.31.0 workspace đã được xác minh ở `REBUILD-001`. Implementation dùng standard library và chỉ phụ thuộc nội bộ vào `orbit_core`; không thêm third-party dependency, network, GPUI, async runtime, persistence hoặc provider adapter.

Historical CORE/AI reports vẫn được giữ nguyên. Source hiện tại là reconstructed implementation theo specification, không được coi là identical với historical source.

## Core Foundation

`orbit_core` cung cấp Orbit identity, version metadata, pinned upstream tag/revision, `OrbitEnvironment` và typed `LocalFirstPolicy` getters. Zero Cost Lock mặc định bật; account required và auto-update mặc định tắt. Đây là policy declaration, chưa phải native startup enforcement.

## Model Registry

`orbit_models` dùng `ProviderId + ModelId` làm composite identity, không collision giữa các provider. Registry dùng deterministic ordering, bounded capacity, duplicate registration trả typed error và không silently overwrite.

## Provider Targets

Giữ chính xác sáu target: `agnes-ai`, `clinepass`, `groq`, `opencode-go`, `opencode-zen`, `openrouter`. OpenCode Go và Zen là hai identity riêng. Registration không đồng nghĩa provider adapter hoặc runtime availability.

## Zero Cost Lock

Routing phân biệt verified free, verified covered entitlement, paid, potential overage và unknown. Khi bật lock, paid/unknown/potential overage và evidence stale bị loại; covered entitlement chỉ hợp lệ với evidence fresh. Không có paid fallback.

## Routing Modes

Hard filters chạy trước ranking: access, provider terms, availability, cost, capabilities, checked context/output budget, quota, rate limit và freshness. Balanced, QualityFirst, SpeedFirst và ExplicitPreferred đều deterministic; tie-break cuối là composite identity. Exclusion trả structured reason.

## Benchmark Evidence

Benchmark chỉ ảnh hưởng ranking khi identity trùng, verified, comparable và fresh. Không chạy benchmark thật và không fabricate score; test dùng synthetic fixtures.

## Request & Usage Tracking

Logical request, network attempt và usage event được tách riêng. Partial/final sparse event được reconcile, duplicate/out-of-order được xử lý trong retention window, unknown token giữ `None`, cached/reasoning là breakdown và không cộng lần hai. Failed/cancelled usage vẫn retained.

## Performance Intelligence

TTFT dùng request start tới meaningful output đầu tiên. TPS dùng output token count và first-to-last meaningful output interval; empty/zero interval và timing invalid không tạo metric giả. Chỉ observed samples được aggregate theo composite identity trong bounded rolling store.

## Quota & Rate Limit Intelligence

Quota hỗ trợ account/provider/model/shared scopes và per-minute, rolling, daily, weekly, monthly, provider-defined windows. Fresh exhausted window block; unknown mặc định block; UserApproved chỉ vượt unknown quota filter, không bypass access/terms/cost. Rate-limit active, unknown, stale và expired cooldown đều block; không tự retry, reset hoặc gửi request.

## Freshness & Reconciliation

Observation cũ không overwrite observation mới. Unknown không xóa exhaustion. Reset timestamp đã qua chuyển evidence thành stale cho tới khi có observation mới. Freshness được đánh giá tại routing time.

## Memory Bounds & Retention Semantics

Bound được áp dụng cho registered models, attempts/event IDs, performance model buckets/samples và quota/rate-limit observations. Usage summary phản ánh retained attempts; event deduplication chỉ được bảo đảm trong retention window, không tuyên bố global exactly-once.

## Observatory Read Model

`ObservatoryModel` tạo local snapshot gồm retained usage, performance summaries, quota observations và rate-limit observations. Không chứa prompt, response, source code, credential hoặc outbound telemetry.

## Recovery Integration Boundary

`orbit_agent` không bị sửa. Final regression vẫn chạy đủ 8 recovery tests. Shared model identity, routing outcome và request/attempt mapping chỉ được chuẩn bị qua public domain types; integration thật thuộc `REBUILD-004`.

## Compilation Results

Đã chạy pinned toolchain:

```text
cargo +1.100.0-x86_64-pc-windows-gnu metadata --format-version 1 --no-deps --locked
cargo +1.100.0-x86_64-pc-windows-gnu check -p orbit_core -p orbit_models -p orbit_agent --locked
```

Metadata nhận diện `orbit_core`, `orbit_models`, `orbit_agent`; targeted check exit 0.

## Test Results by Crate

- `orbit_core`: 4 unit tests pass.
- `orbit_models`: 2 unit tests, 6 model/routing integration tests và 9 intelligence integration tests pass; 0 failed.
- `orbit_agent`: 8 recovery regression tests pass.

## Formatting & Clippy

```text
cargo +1.100.0-x86_64-pc-windows-gnu fmt -p orbit_core -p orbit_models -p orbit_agent -- --check
cargo +1.100.0-x86_64-pc-windows-gnu clippy -p orbit_core -p orbit_models -p orbit_agent --all-targets --locked
```

Hai lệnh exit 0.

## Compiler & Logic Fixes

- Cho phép Cargo tạo lockfile hợp lệ sau khi đăng ký hai crate mới; không dùng `cargo update` unrelated.
- Sửa borrow overlap trong bounded performance store.
- Dùng derived default cho freshness và loại bỏ unused/redundant code theo compiler/Clippy.
- Tách rate-limit active, unknown/stale và expired cooldown trong routing exclusion.
- Bổ sung test cho overflow, unknown-quota approval, hard-filter reasons và SpeedFirst.

## Cargo.lock Changes

`native/Cargo.lock` được Cargo cập nhật sau khi thêm `orbit_core` và `orbit_models`. Hai crate chỉ dùng standard library/`orbit_core`; không thêm third-party package. Lockfile hash sau verification: `e10718b778ee35ccaef51ba98af20fe2444746fe61fa7ae6c855d3a30bf4899f`.

## Source Integrity

- Upstream revision vẫn là `d62d34e7670e83f6972ce583a54530bab66e8d9e`.
- `orbit_agent` production source không bị sửa trong task này.
- Không tạo `orbit_tasks`, provider adapter, network call, persistence, UI hoặc native runtime.
- `git diff --check` pass; required source không bị ignore.

## Changed Files

Source:

- `native/Cargo.toml`
- `native/Cargo.lock`
- `native/crates/orbit_core/Cargo.toml`
- `native/crates/orbit_core/src/orbit_core.rs`
- `native/crates/orbit_models/Cargo.toml`
- `native/crates/orbit_models/src/orbit_models.rs`
- `native/crates/orbit_models/src/model.rs`
- `native/crates/orbit_models/src/registry.rs`
- `native/crates/orbit_models/src/routing.rs`
- `native/crates/orbit_models/src/usage.rs`
- `native/crates/orbit_models/src/performance.rs`
- `native/crates/orbit_models/src/quota.rs`
- `native/crates/orbit_models/tests/model_tests.rs`
- `native/crates/orbit_models/tests/intelligence_tests.rs`

Documentation:

- `docs/tasks/REBUILD-002.md`
- `docs/reports/REBUILD-002.md`
- `docs/STATUS.md`
- `docs/architecture/MODEL_ROUTING_SPEC.md`
- `docs/architecture/AI_GATEWAY_SPEC.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/architecture/REBUILD_ROADMAP.md`
- `docs/architecture/SOURCE_INVENTORY.md`
- `docs/design/FEATURE_TRACEABILITY.md`

## Remaining Integration Gaps

- Provider adapters, credentials, live pricing/quota and runtime availability chưa triển khai hoặc verify.
- Native application build/runtime, data isolation first launch và startup enforcement chưa chạy.
- Task engine và agent integration chưa triển khai.

## Risks & Blockers

Không có unresolved critical domain bug trong scope. Agnes AI contract và ClinePass protocol vẫn là research blocker; Zero Cost Lock giữ behavior conservative. Full Zed application build không nằm trong task verification.

## Next Task

`REBUILD-003` — Sequential Task Engine Reconstruction.
