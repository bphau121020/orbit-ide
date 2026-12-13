# AI-DOMAIN-002 Report

## Status

Implementation: `COMPLETE`

Static Review: `PASS`

Compilation: `DEFERRED_HOME`

Tests: `DEFERRED_HOME`

Overall: `PARTIAL`

## Summary

Đã mở rộng `orbit_models` với request/attempt tracking, token usage reconciliation, monotonic TTFT/TPS measurement, bounded per-model performance aggregation, scoped multi-window quota, rate-limit cooldown và local Observatory read model. Không thêm crate hoặc dependency; không có network, provider adapter, GPUI, persistence hay background polling.

## Request & Usage Tracking

- `RequestId`, `AttemptId`, `EventId`, composite model identity và request lifecycle tách biệt.
- Bounded tracker mặc định giữ tối đa 1.024 attempts và 4.096 event IDs; caller có thể chọn capacity khác.
- Duplicate event trả `Duplicate`; older usage trả `OutOfOrder`.
- Partial/final reconciliation giữ field đã biết khi final sparse.
- Unknown token count giữ `None`; không mặc định zero.
- Total dùng provider total hoặc checked input + output; cached/reasoning là breakdown, không cộng lần hai.
- Usage của failed/cancelled/rate-limited/quota-exhausted attempts vẫn được tổng hợp.
- Không suy diễn billing từ completion outcome.

## TPS & TTFT Measurement

- `RequestTiming` nhận monotonic `Duration` từ caller.
- TTFT tính từ start đến meaningful output đầu tiên; empty chunk bị bỏ qua.
- Output TPS tính bằng output tokens / first-to-last meaningful output duration.
- Missing token, missing first token, zero duration, out-of-order và overflow trả domain error.
- Không dùng HTTP headers hoặc toàn request latency làm generation duration.

## Performance Aggregation

- Rolling window bounded bằng `VecDeque` cho mỗi composite model identity.
- Chọn rolling average vì đơn giản, deterministic và dễ audit hơn EWMA trong source-first milestone.
- Chỉ `MetricSource::Observed` được aggregate; estimated sample bị ignore.
- Summary có latest, count, average TPS/TTFT, recent TTFT, freshness và confidence.
- Không trộn provider/model và không lưu unbounded performance history.

## Quota Scopes & Windows

- Scope: account, provider, model và shared group; identifier là opaque local ID, không phải API key.
- Window: per-minute, rolling, daily, weekly, monthly và provider-defined.
- Request/token limits, remaining values, reset, source và observed timestamp đều optional/evidence-based.
- Bất kỳ applicable fresh exhausted window hoặc scope nào cũng block.
- Không hardcode provider limit/window và không giả định quota độc lập theo model.

## Rate Limit Handling

- Biểu diễn active state, duration/timestamp retry-after, unknown retry time và expired cooldown.
- Cooldown hết hạn không thành available; router coi `ExpiredCooldown` như unknown/block.
- Không tự retry, gửi request, rotate credential hoặc coi quota đã phục hồi.

## Freshness & Reconciliation

- Freshness do caller truyền, không hardcode thành provider fact.
- Older observation không ghi đè newer; exact duplicate được nhận diện.
- Unknown observation không xóa known exhaustion.
- Reset time đã qua làm quota stale khi caller gọi explicit refresh; không tự local reset.
- Fresh exhaustion ưu tiên block kể cả khi window khác stale.

## Registry Integration

- Giữ nguyên public fields của `ModelRecord`; observation stores nằm trong private `ModelRegistry` maps.
- Registry projection cập nhật performance/quota/rate-limit cho router.
- Multi-scope quota/rate-limit được gộp conservative.
- Không đổi exact six provider targets, Zero Cost Lock, access/terms/cost filters, PotentialOverage, unknown-quota policy hoặc deterministic ranking.

## Observatory Read Model

- `ObservatoryModel` cung cấp usage, request/attempt counts, performance summary, quota state/windows và rate-limit observations.
- Dữ liệu chỉ ở local memory; không chứa full prompt, response, source code hoặc credential.
- Không phải outbound telemetry.

## Test Source Prepared

Đã thêm `tests/intelligence_tests.rs` cho identity, duplicate handling, partial/final reconciliation, missing/cached tokens, failed/cancelled usage, overflow, TTFT/TPS, invalid timing, bounded aggregation, metric isolation, estimated exclusion, shared/multiple quota scopes/windows, exhaustion, unknown/stale/reset, rate-limit cooldown, registry integration, Observatory và routing safety regression.

Không chạy test và không ghi nhận PASS theo `SOURCE_FIRST_BUILD_LATER`.

## Static Review

- Dependency direction: chỉ `orbit_core`; không thêm third-party dependency.
- Numeric safety: checked token addition, u128 TPS calculation, checked aggregation và checked conversion.
- Time semantics: monotonic duration cho elapsed; explicit timestamp/freshness cho observations.
- Memory: performance samples và request/event history đều bounded.
- Duplicate accounting: event IDs và observation reconciliation.
- Không có network, GPUI, persistence, background task, secret storage hoặc provider parsing.
- Không có source comment mới; không có `unsafe`, `panic!`, `todo!`, `unimplemented!` hoặc production `unwrap`.
- Delimiter/static source audit pass; compilation chưa được xác minh.

## Changed Files

Source:

- `native/crates/orbit_models/Cargo.toml`
- `native/crates/orbit_models/src/orbit_models.rs`
- `native/crates/orbit_models/src/usage.rs`
- `native/crates/orbit_models/src/performance.rs`
- `native/crates/orbit_models/src/quota.rs`
- `native/crates/orbit_models/src/registry.rs`
- `native/crates/orbit_models/src/routing.rs`
- `native/crates/orbit_models/tests/intelligence_tests.rs`

Documentation:

- `docs/tasks/AI-DOMAIN-002.md`
- `docs/reports/AI-DOMAIN-002.md`
- `docs/STATUS.md`
- `docs/architecture/MODEL_ROUTING_SPEC.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/design/FEATURE_TRACEABILITY.md`

## Unverified Assumptions

- Rust compiler/lints có thể yêu cầu chỉnh syntax hoặc borrow details sau home verification.
- Adapter tương lai phải cung cấp meaningful-output signal và monotonic timing đúng semantics.
- Quota scope identifiers và window evidence phụ thuộc provider adapter chưa triển khai.

## Risks & Blockers

- Compilation/tests chưa chạy tại máy công ty.
- Agnes AI contract và ClinePass public protocol/quota evidence vẫn là blocker từ AI-RESEARCH-001.
- Runtime provider integration chưa được xác minh; task này chỉ có domain state.

## Home Verification

```text
cargo check -p orbit_models
cargo test -p orbit_models
```

Queue đã gộp thành `AI-DOMAIN-CHECK` và `AI-DOMAIN-TEST`; không tạo lần chạy Cargo trùng lặp.

## Next Task

Dừng để Product Owner review.