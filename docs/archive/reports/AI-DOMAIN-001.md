# AI-DOMAIN-001 Report

## Status

- Implementation: `DONE`
- Static Review: `PASS`
- Compilation: `DEFERRED_HOME`
- Tests: `DEFERRED_HOME`
- Overall: `PARTIAL / UNVERIFIED`

## AI-RESEARCH-001 Correction

AI-DOMAIN-001 đã dùng sai provider targets do nhầm upstream Zed providers với Orbit targets. Danh sách đúng là Agnes AI, ClinePass, Groq, OpenCode Go, OpenCode Zen và OpenRouter. Source constants, fixtures, quota policy và routing modes đã được sửa trong AI-RESEARCH-001. Compilation/tests của cả foundation và correction vẫn `DEFERRED_HOME`; lịch sử `UNVERIFIED` được giữ nguyên.

## Summary

Đã tạo crate độc lập `native/crates/orbit_models` cho model registry, capability/cost/quota policy và deterministic smart routing. Crate không tích hợp GPUI, Zed agent runtime, HTTP, persistence hoặc provider API.

## Source

- `src/model.rs`: composite identity, capabilities, cost/access/availability, benchmark và performance metadata.
- `src/quota.rs`: quota, rate limit và quota observation.
- `src/registry.rs`: `ModelRecord`, registry ổn định bằng `BTreeMap`, duplicate/update validation.
- `src/routing.rs`: hard filters, Zero Cost Lock, numeric safety, waiting states và deterministic ranking.
- `tests/model_tests.rs`: synthetic test contract cho eligibility, ranking, stale/unknown data và tie cases.

## Policy

- Zero Cost Lock mặc định lấy từ `orbit_core::LocalFirstPolicy`.
- Paid và unknown cost bị chặn khi lock bật.
- Covered-by-plan chỉ eligible khi entitlement được xác minh.
- Unknown provider access, availability, required capability, budget, quota, rate limit hoặc metadata không được coi là eligible.
- Sáu provider target cũ trong task này là sai và đã được thay thế bởi correction AI-RESEARCH-001. Xem `docs/architecture/PROVIDER_CAPABILITY_MATRIX.md`.

## Routing

Hard filters chạy trước ranking theo thứ tự provider access, availability, cost, capabilities, token budgets, quota/rate limit và metadata freshness.

Ranking sau eligibility dùng:

1. Task suitability.
2. Verified và fresh benchmark.
3. Fresh observed throughput.
4. Fresh observed latency.
5. User preference.
6. Composite identity làm tie-break cuối.

Số liệu ranking dùng integer; token budget dùng `checked_add`; overflow trả `InvalidRequest`. Estimated/unknown hoặc stale evidence không ảnh hưởng ranking.

## Synthetic Tests Prepared

Đã chuẩn bị test cho:

- Composite identity và duplicate registration.
- Sáu provider target unverified mặc định.
- Provider availability/access.
- Paid, unknown cost và unverified entitlement.
- Required capability unsupported/unknown.
- Context/output budgets và numeric overflow.
- Exhausted/unknown quota và rate limit.
- Stale/unknown metadata.
- Suitability, verified benchmark, observed performance và user preference ranking.
- Estimated/stale evidence bị bỏ qua.
- Deterministic tie theo composite identity, không phụ thuộc insertion order.

Các test chưa được chạy theo `SOURCE_FIRST_BUILD_LATER`; không ghi nhận PASS.

## Workspace Integration

- Thêm `crates/orbit_models` vào workspace members.
- Thêm `orbit_models` vào workspace dependencies.
- Dependency crate: chỉ `orbit_core`; không thêm third-party dependency.
- Không sửa source Zed application hoặc CORE-001-FIX implementation.
- Không sửa `Cargo.lock` trong task.

## Static Verification

- Kiểm tra file tree và workspace manifest bằng CLI text.
- Không phát hiện source comment trong crate.
- Không phát hiện `unsafe`, `panic!`, `todo!`, `unimplemented!` hoặc `unwrap` trong production source.
- Không phát hiện dependency GPUI, language_models, networking, async runtime hoặc serialization.
- `Cargo.lock` tồn tại với SHA-256 `2fc9e01e17eb5a88c720e889962dbf6fca82ea21e371595bd2b55947463d9a1d`; task không chạy Cargo và không ghi file này.

## Deferred Home Verification

```text
cargo check -p orbit_models
cargo test -p orbit_models
```

Hai mục đã được thêm vào `BUILD_VERIFICATION_QUEUE.md` với trạng thái `DEFERRED_HOME`.

## Changed Files

Native:

- `native/Cargo.toml`
- `native/crates/orbit_models/Cargo.toml`
- `native/crates/orbit_models/src/orbit_models.rs`
- `native/crates/orbit_models/src/model.rs`
- `native/crates/orbit_models/src/quota.rs`
- `native/crates/orbit_models/src/registry.rs`
- `native/crates/orbit_models/src/routing.rs`
- `native/crates/orbit_models/tests/model_tests.rs`

Documentation:

- `docs/tasks/AI-DOMAIN-001.md`
- `docs/reports/AI-DOMAIN-001.md`
- `docs/STATUS.md`
- `docs/architecture/MODEL_ROUTING_SPEC.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/design/FEATURE_TRACEABILITY.md`

## Remaining Debt

- Compile/lint/test verification tại máy nhà.
- Provider metadata và quota headers chưa xác minh bằng tài liệu/provider runtime.
- Gateway, network adapters, persistence và UI integration ngoài phạm vi task.

## Next

Dừng để Product Owner review. Không tự động bắt đầu task tiếp theo.