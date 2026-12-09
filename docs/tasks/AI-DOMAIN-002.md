# AI-DOMAIN-002 — Usage, Quota & Performance Intelligence

## Objective

Mở rộng `orbit_models` với request/attempt tracking, token usage reconciliation, TTFT/TPS measurement, bounded performance aggregation, quota scopes/windows, rate-limit state và observatory read model.

## Scope

- Thêm `usage.rs`, `performance.rs`; mở rộng `quota.rs`.
- Tích hợp observations vào `ModelRegistry` mà không tạo crate mới.
- Giữ routing safety, exact provider targets và Zero Cost Lock.
- Không triển khai tokenizer, transport, adapter, persistence hoặc UI.

## Restrictions

- Không gọi API hoặc yêu cầu credentials.
- Không thêm dependency, background polling hoặc global mutable state.
- Không chạy Cargo/native application.
- Không thêm source comments.
- Không sửa Zed application source, CORE-001-FIX hoặc prototype.
- Không commit, push hoặc deploy.

## Verification

- Static source review tại máy công ty.
- `cargo check -p orbit_models` và `cargo test -p orbit_models`: `DEFERRED_HOME`.

## Next

Dừng để Product Owner review.