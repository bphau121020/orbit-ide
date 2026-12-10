# MODEL_ROUTING_SPEC — ARCH-002

## REBUILD-002 verification status

`orbit_core` và `orbit_models` đã được reconstructed trong full workspace. Registry/routing hiện có source typed và đã pass targeted `check`, synthetic tests, formatting và Clippy bằng pinned toolchain. Các provider target vẫn là registration identities; không có provider adapter hoặc runtime availability claim.

## REBUILD-004 integration status

Recovery uses `ModelRegistry::route` as the only eligibility boundary. `RoutingRequest::excluded_models` carries failed models within one recovery sequence, using composite `ModelKey` identity and `ExcludedByRecovery` evidence. `DomainCoordinator` enforces the `orbit_core` Zero Cost Lock policy at route time and never fabricates a paid or unknown fallback. Dispatch-time Gateway revalidation remains required for future runtime integration.

Implementation giữ hard-filter-first semantics: access, terms, availability, fresh cost eligibility, capability, checked context/output budget, quota, rate limit và metadata freshness. Unknown/stale evidence không được nâng thành eligible; routing decision trả exclusion reason có cấu trúc và deterministic identity tie-break.

## 1. Mục đích

Smart routing chọn model/provider phù hợp cho từng task, kèm Zero Cost Lock mặc định bật.

## 2. Model registry (orbit_models)

| Trường | Mô tả | Nguồn dữ liệu |
| :--- | :--- | :--- |
| provider_id | ID provider | Cấu hình local |
| model_id | ID model | Provider hoặc local |
| display_name | Tên hiển thị | Cấu hình local |
| capabilities | Khả năng (code, chat, etc.) | Provider-reported / local |
| context_window | Cửa sổ ngữ cảnh | Provider-reported |
| tool_calling | Hỗ trợ tool calling | Provider-reported |
| streaming | Hỗ trợ streaming | Provider-reported |
| cost_classification | Free / Paid / Unknown | Provider-reported / local |
| benchmark_metadata | Mã benchmark, nguồn, ngày, độ tin cậy | Local (không gọi API liên tục) |
| availability | Có sẵn không | Locally observed |
| quota_state | Trạng thái quota | Locally observed / provider header |
| rate_limit_state | Trạng thái rate limit | Locally observed |
| observed_tps | Tokens per second thực tế | Locally observed |
| observed_ttft | Time to first token thực tế | Locally observed |
| last_updated | Cập nhật lần cuối | Local |

Phân biệt: provider-reported metadata, locally observed metrics, benchmark data, estimated values. Không dùng số benchmark giả làm dữ liệu thật.

## 3. Zero Cost Lock

- Mặc định bật.
- Không gửi request có khả năng phát sinh phí khi cost eligibility không xác định.
- Không tự động chuyển sang paid model.
- Quota unknown không được trình bày như unlimited.

## 4. Routing pipeline (10 bước)

1. Authorized provider access và terms.
2. Provider availability.
3. Zero Cost eligibility.
4. Required capabilities.
5. Context budget.
6. Quota/rate limit eligibility.
7. Task suitability.
8. Coding quality evidence.
9. Observed latency/throughput.
10. User preferences.

## 5. Trạng thái khi không có model phù hợp

- `WAITING_FOR_QUOTA`
- `WAITING_FOR_PROVIDER`
- `WAITING_FOR_USER`

Không retry vô hạn. Bounded retry, backoff, cancellation, circuit-breaking ưu tiên cơ chế upstream có sẵn.

## 6. Unverified assumptions

- Routing algorithm đã có source tại `native/crates/orbit_models`, chưa verify bằng compile/test.
- Provider quota header chưa verify từ source/provider tài liệu.

## 7. AI-DOMAIN-001 implementation

`orbit_models` là domain crate đồng bộ, không có GPUI, agent runtime, network hoặc persistence. Dependency duy nhất ngoài `std` là `orbit_core` để kế thừa Zero Cost Lock mặc định.

### Public domain model

- Composite identity: `ProviderId + ModelId`.
- Metadata: context window, output limit, capability states, cost classification và timestamp.
- Runtime state: provider access, availability, quota và rate limit.
- Evidence: benchmark có `Verified/Estimated/Unknown`; performance dùng integer metrics và sample count.
- Registry: `BTreeMap` để lookup và iteration ổn định.

### Provider targets

Sáu target chính thức: Agnes AI, ClinePass, Groq, OpenCode Go, OpenCode Zen và OpenRouter. `ModelRecord::unverified` đặt access, terms, availability, capability, cost, quota và rate limit về unknown/unverified; không target nào tự động eligible. OpenCode Go và Zen luôn dùng provider identity riêng.

### Hard-filter order

1. Provider access và terms.
2. Availability.
3. Zero Cost Lock.
4. Required capabilities.
5. Context và output budget.
6. Quota và rate limit.
7. Metadata freshness.

Unknown data tại hard-filter không được diễn giải thành eligible. Phép cộng token dùng `checked_add`; overflow trả `InvalidRequest`.

### Quota unknown policy

Mặc định `UnknownQuotaPolicy::Block`. `UserApproved` chỉ cho phép unknown quota vượt riêng quota filter sau khi access authorized, terms allowed, cost eligible và không có exhaustion/rate-limit active. Policy này không bypass bất kỳ hard filter nào khác. `Stale` là trạng thái riêng và vẫn bị block.

### Routing modes

- `Balanced`: suitability → comparable verified/fresh benchmark → fresh throughput → fresh latency → preference → identity.
- `QualityFirst`: comparable verified/fresh benchmark → suitability → performance → preference → identity.
- `SpeedFirst`: fresh throughput → fresh latency → suitability → comparable benchmark → preference → identity.
- `ExplicitPreferred`: preferred model eligible được đưa lên đầu; nếu ineligible hoặc không tồn tại, trả `PreferredModelOutcome` có reason rồi fallback theo Balanced.

Benchmark chỉ comparable khi trùng exact benchmark name được request chọn. Estimated/unknown/stale evidence không ảnh hưởng ranking. Composite identity là tie-break cuối nên fallback không phụ thuộc insertion order.

### Routing states

- `Selected`
- `WaitingForQuota`
- `WaitingForProvider`
- `WaitingForUser`
- `NoCompatibleModel`
- `InvalidRequest`

### Verification state

- Static source review: hoàn thành.
- `cargo check -p orbit_models`: `DEFERRED_HOME`.
- `cargo test -p orbit_models`: `DEFERRED_HOME`.

## 8. AI-DOMAIN-002 observations

### Request và usage

- Logical `RequestId` tách khỏi từng `AttemptId`; retry/failover giữ usage của attempt trước.
- `EventId` chống double-count trong bounded local tracker.
- Token fields dùng `Option<u64>`; unknown không biến thành zero.
- Provider-reported, estimated và unknown source được phân biệt.
- Partial/final usage dùng timestamp và completeness; sparse final giữ field partial đã biết.
- Total chỉ lấy provider total hoặc input + output; cached/reasoning không cộng lần hai.
- Failed, cancelled, rate-limited và quota-exhausted attempt vẫn giữ usage quan sát được.

### TTFT, TPS và aggregation

- Timing dùng monotonic `Duration`; wall clock chỉ dùng cho observation freshness.
- TTFT đo từ request start đến meaningful output đầu tiên; empty chunk không tính.
- Output TPS dùng output token count chia cho khoảng first-to-last meaningful output, không dùng toàn request latency.
- Missing tokens, zero duration, out-of-order hoặc overflow trả unknown/error domain.
- Mỗi composite model có rolling window bounded; chỉ observed sample hợp lệ được aggregate.
- Summary cung cấp latest, sample count, rolling average, recent TTFT, freshness và confidence.

### Quota và rate limit

- Scope hỗ trợ account, provider, model và shared group bằng opaque local identifier; không lưu API key.
- Window hỗ trợ per-minute, rolling, daily, weekly, monthly và provider-defined mà không hardcode provider limit.
- Bất kỳ applicable fresh exhausted window nào cũng block; available scope không che exhausted scope khác.
- Unknown metadata không xóa known exhaustion; older observation không ghi đè newer observation.
- Reset timestamp đã qua làm state stale cho đến khi có evidence mới.
- Cooldown hết hạn thành `ExpiredCooldown`, vẫn bị router block như unknown; không tự gửi request hoặc coi quota available.

### Registry và Observatory

- Observation state nằm trong `ModelRegistry` private maps để giữ compatibility của `ModelRecord`.
- Router tiếp tục dùng projection fresh/conservative và không thay đổi access, terms, cost hoặc capability hard filters.
- Read model local chứa usage summary, request/attempt counts, performance summary, quota windows và rate-limit observations; không chứa prompt, response, source code hoặc credentials.
- Không có network, persistence, background timer hoặc provider-specific parsing.
