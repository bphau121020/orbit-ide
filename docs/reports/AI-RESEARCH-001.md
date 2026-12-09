# AI-RESEARCH-001 Report

## Status

- Research Verification: `PARTIAL`
- Domain Corrections: `DONE`
- Static Review: `PASS`
- Provider Runtime Integration: `NOT_VERIFIED`
- Compilation: `DEFERRED_HOME`
- Tests: `DEFERRED_HOME`
- Overall: `DONE (PARTIAL / UNVERIFIED)`

## Summary

Đã nghiên cứu đúng sáu provider target bằng website/documentation chính thức và sửa sai lệch AI-DOMAIN-001. Sáu product identities đã được xác định; ClinePass, Groq, OpenCode Go, OpenCode Zen và OpenRouter có authorized external API/client path được tài liệu chính thức xác nhận. Agnes AI được xác định là Agnes Code nhưng public inference-provider contract phù hợp cho Orbit chưa đủ rõ.

Không gọi provider API, không dùng credential thật và không triển khai adapter.

## Provider Identity Verification

| Provider | Identity | Result |
| :--- | :--- | :--- |
| Agnes AI | Agnes Code desktop/CLI/API agent | `VERIFIED_IDENTITY`, `NEEDS_OWNER_CLARIFICATION` cho provider contract |
| ClinePass | Subscription open-weight models của Cline | `VERIFIED` |
| Groq | GroqCloud developer API | `VERIFIED` |
| OpenCode Go | Subscription inference plan | `VERIFIED` |
| OpenCode Zen | Pay-as-you-go OpenCode Models/Console gateway | `VERIFIED` |
| OpenRouter | Unified public model API | `VERIFIED` |

## Provider Capability Matrix

Matrix đầy đủ nằm tại `docs/architecture/PROVIDER_CAPABILITY_MATRIX.md`. Capability được phân loại `VERIFIED`, `UNKNOWN`, `UNSUPPORTED`; không suy diễn từ marketing "OpenAI-compatible".

## Official Sources

Kiểm tra ngày `2026-12-09`:

- `https://agnescode.agnes-ai.com/`
- `https://agnescode.agnes-ai.com/docs/getting-started/providers/`
- `https://cline.bot/product-hunt`
- `https://console.groq.com/docs/api-reference`
- `https://console.groq.com/docs/rate-limits`
- `https://console.groq.com/docs/errors`
- `https://console.groq.com/docs/billing-faqs`
- `https://opencode.ai/docs/console/harnesses/`
- `https://opencode.ai/docs/console/go/`
- `https://opencode.ai/docs/console/api/models`
- `https://opencode.ai/docs/console/api/inference/`
- `https://openrouter.ai/developers`
- `https://openrouter.ai/docs/api/api-reference/models/get-models`
- `https://openrouter.ai/pricing`
- `https://openrouter.ai/support/`

Không dùng blog/community source để nâng capability thành `VERIFIED`.

## Authorized Access

- Agnes AI: product có API/embed statement nhưng chưa đủ evidence cho model inference provider contract; disabled.
- ClinePass: official page cho phép dùng ClinePass API key với coding agent khác; endpoint/protocol public docs vẫn unknown; disabled.
- Groq: public API key access verified; disabled cho đến khi user configuration và billing tier được xác minh.
- OpenCode Go/Zen: personal/service API key và third-party harness access verified; hai identity tách riêng.
- OpenRouter: public bearer API key access verified; disabled cho đến khi user configuration, model pricing và limits được xác minh.

Subscription app access không tự động được Orbit xem là API entitlement. Không sử dụng session cookie/private token hoặc private endpoint.

## Cost & Quota Findings

- ClinePass có subscription và cảnh báo additional processing fee; không coi là unlimited hoặc zero-overage.
- Groq có Free tier giới hạn và Developer pay-as-you-go.
- OpenCode Go có rolling/weekly/monthly allowances và optional Extra Usage; Extra Usage tạo `PotentialOverage`.
- OpenCode Zen là pay-as-you-go; promotional/free model không được coi là free vĩnh viễn.
- OpenRouter có paid token billing và free-model caps; chỉ exact model với fresh zero-price evidence mới có thể `VerifiedFree`.
- Agnes inference pricing/quota contract `UNKNOWN`.

Đã thêm `CostClassification::PotentialOverage`, `QuotaState::Stale` và `UnknownQuotaPolicy`. Unknown quota mặc định block; user approval chỉ vượt quota-unknown filter sau các access/terms/cost hard filters.

## Adapter Readiness

- Agnes AI: `BLOCKED_PENDING_OWNER_CLARIFICATION`.
- ClinePass: `BLOCKED_PENDING_DOCUMENTATION`; có thể adapt `crates/open_ai/` chỉ sau khi protocol chính thức được xác nhận.
- Groq: adapt `crates/open_ai/`.
- OpenCode Go: adapt/reuse `crates/opencode/`, cần entitlement/quota mapping.
- OpenCode Zen: adapt/reuse `crates/opencode/`, paid mặc định.
- OpenRouter: reuse `crates/open_router/` và transport `crates/open_ai/`.

Không adapter nào được triển khai hoặc runtime verified.

## Domain Corrections

- Exact targets: `agnes-ai`, `clinepass`, `groq`, `opencode-go`, `opencode-zen`, `openrouter`.
- Xóa Anthropic/OpenAI/Ollama/LMStudio khỏi Orbit target constant; không xóa upstream Zed providers.
- OpenCode Go và Zen dùng separate composite identity.
- Thêm provider terms state và hard filter.
- Thêm `PotentialOverage`, quota stale và optional user-approved unknown-quota policy.
- Zero Cost Lock vẫn block paid, unknown, unverified entitlement và potential overage.

## Routing Mode Review

- `Balanced`: suitability-first provisional policy.
- `QualityFirst`: comparable verified/fresh benchmark-first; exact benchmark name phải khớp.
- `SpeedFirst`: valid fresh observed throughput/latency-first.
- `ExplicitPreferred`: eligible preferred model được chọn trước; ineligible/not-found trả `PreferredModelOutcome` và fallback Balanced deterministic.

Không mode nào bypass hard filters.

## Test Source Prepared

Đã bổ sung/sửa synthetic tests cho exact targets, Go/Zen separation, access/cost/entitlement, exhausted/unknown/stale quota, authorized unknown-quota policy, cost safety, Balanced, Quality First, Speed First, eligible/ineligible preferred model và deterministic fallback.

Không test nào được chạy; không ghi nhận PASS.

## Static Review

- Scope chỉ sửa `orbit_models` và tài liệu.
- Không thêm dependency, HTTP transport hoặc adapter.
- Không có source comment mới.
- Không có GPUI, networking, persistence hoặc async dependency trong `orbit_models`.
- Không chạy Cargo/native app/provider API.
- `Cargo.lock` không được sửa bởi task.

## Changed Files

Source:

- `native/crates/orbit_models/src/model.rs`
- `native/crates/orbit_models/src/quota.rs`
- `native/crates/orbit_models/src/registry.rs`
- `native/crates/orbit_models/src/routing.rs`
- `native/crates/orbit_models/tests/model_tests.rs`

Documentation:

- `docs/tasks/AI-RESEARCH-001.md`
- `docs/architecture/PROVIDER_CAPABILITY_MATRIX.md`
- `docs/reports/AI-RESEARCH-001.md`
- `docs/architecture/AI_GATEWAY_SPEC.md`
- `docs/architecture/MODEL_ROUTING_SPEC.md`
- `docs/architecture/BUILD_VERIFICATION_QUEUE.md`
- `docs/reports/AI-DOMAIN-001.md`
- `docs/STATUS.md`
- `docs/design/FEATURE_TRACEABILITY.md`
- `docs/superpowers/plans/2026-12-09-ai-research-001.md`

## Owner Clarifications Required

Agnes AI: xác nhận Orbit target là Agnes Code agent API/ACP interoperability hay một Agnes-hosted model inference service khác. Không chọn contract dựa trên tên tương tự.

## Deferred Home Verification

```text
cargo check -p orbit_models
cargo test -p orbit_models
```

## Risks & Blockers

- Provider pricing, model catalog và limits thay đổi theo thời gian; cần freshness policy ở adapter/persistence task sau.
- ClinePass public endpoint/protocol/quota headers chưa đủ tài liệu.
- Agnes model-provider contract chưa xác định.
- Không có runtime evidence cho auth, streaming, error mapping hoặc quota parsing.

## Next Task

Dừng để Product Owner review. Không tự động bắt đầu task tiếp theo.