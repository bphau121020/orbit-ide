# ORBIT IDE — TASK REBUILD-002

## Core & Model Intelligence Reconstruction

## Phạm vi

Task này tái triển khai domain portion của `CORE-001`, `AI-DOMAIN-001`, `AI-RESEARCH-001` và `AI-DOMAIN-002` trong full workspace đã được reconstructed ở `REBUILD-001`.

Chỉ tạo hai crate:

- `native/crates/orbit_core/`
- `native/crates/orbit_models/`

Không tạo `orbit_tasks`, `orbit_ai`, `orbit_store` hoặc provider adapter; không sửa production source của `orbit_agent` hay Zed upstream.

## Contract đã triển khai

- `orbit_core`: Orbit identity, version/upstream metadata, `LocalFirstPolicy`, Zero Cost Lock mặc định bật, account không bắt buộc, auto-update mặc định tắt và personal-use environment semantics.
- `orbit_models`: typed composite model identity, exact six provider targets, registry bounded/deterministic và duplicate policy rõ ràng.
- Routing: hard filters trước ranking, checked arithmetic, structured exclusion reasons, Balanced/QualityFirst/SpeedFirst/ExplicitPreferred và stable identity tie-break.
- Safety: cost classification, fresh evidence requirement, conservative unknown quota, covered entitlement, không paid fallback khi Zero Cost Lock bật.
- Intelligence: request/attempt/event separation, sparse partial/final reconciliation, duplicate/out-of-order handling, bounded usage retention, monotonic TTFT/TPS, bounded performance aggregation.
- Quota/rate limit: account/provider/model/shared scopes, multiple windows, freshness tại routing time, stale/reset reconciliation, expired cooldown không tự clear.
- Observatory: local read model cho retained usage, request/attempt counts, performance, quota và rate-limit evidence; không prompt/response/source/credential, không network/persistence.

## Verification policy

Pinned toolchain:

```text
cargo +1.100.0-x86_64-pc-windows-gnu
```

Final verification chỉ target hai crate mới và regression `orbit_agent`; không full workspace build, không native runtime, không provider API.

## Boundary

Source mới là reconstructed implementation theo approved specifications. Historical reports được giữ làm supplementary evidence, không tuyên bố source mới identical với source cũ. Integration với task/recovery thuộc `REBUILD-003` và `REBUILD-004`.
