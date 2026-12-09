# PROVIDER_CAPABILITY_MATRIX — AI-RESEARCH-001

Ngày kiểm tra: `2026-12-09`.

## Trạng thái evidence

- `VERIFIED`: tài liệu chính thức công khai xác nhận trực tiếp.
- `UNKNOWN`: không tìm thấy xác nhận chính thức đủ cụ thể.
- `UNSUPPORTED`: tài liệu chính thức xác nhận không hỗ trợ.
- `NEEDS_OWNER_CLARIFICATION`: product identity hoặc intended integration chưa đủ rõ để chọn contract.

Research verification không đồng nghĩa runtime integration verification. Không provider API nào được gọi trong task.

## Identity và authorized access

| Provider ID | Official identity | Website | Third-party client access | Auth | Default |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `agnes-ai` | Agnes Code by Agnes AI: desktop/CLI/API agent product | `https://agnescode.agnes-ai.com/` | `UNKNOWN`; trang chính thức nói có API để embed nhưng không công bố inference-provider contract | `UNKNOWN` | Disabled; `NEEDS_OWNER_CLARIFICATION` |
| `clinepass` | ClinePass subscription for open-weight models | `https://cline.bot/product-hunt` | `VERIFIED`; official page cho phép dùng ClinePass API key với coding agent khác | API key `VERIFIED`; header/base URL `UNKNOWN` | Disabled đến khi endpoint/protocol docs được xác minh |
| `groq` | GroqCloud API | `https://console.groq.com/docs/overview` | `VERIFIED`; public developer API | Bearer API key `VERIFIED` | Disabled đến khi user cấu hình access/cost |
| `opencode-go` | OpenCode Go subscription | `https://opencode.ai/docs/console/go/` | `VERIFIED`; personal/workspace API keys gọi trực tiếp Go API | Bearer OpenCode API key `VERIFIED` | Disabled đến khi entitlement và Extra Usage policy được xác minh |
| `opencode-zen` | OpenCode Zen / Console Models pay-as-you-go gateway | `https://opencode.ai/docs/zen` | `VERIFIED`; official docs cho phép dùng API key với agent khác | Bearer OpenCode API key `VERIFIED` | Disabled; paid mặc định dưới Zero Cost Lock |
| `openrouter` | OpenRouter unified model API | `https://openrouter.ai/developers` | `VERIFIED`; public API cho third-party applications | Bearer API key `VERIFIED` | Disabled đến khi key, model cost và quota được xác minh |

## Capability matrix

`V/U/N` lần lượt là `VERIFIED/UNSUPPORTED/UNKNOWN`.

| Provider | Base URL / protocol | Discovery & IDs | Stream | Tools | Structured output | Context & usage | Rate/quota/reset/retry | Errors |
| :--- | :--- | :--- | :---: | :---: | :---: | :--- | :--- | :--- |
| Agnes AI | `N`; public agent API contract chưa thấy | `N` | N | N | N | N | N | N |
| ClinePass | `N`; official third-party setup referenced nhưng public endpoint docs chưa thấy | Model lineup `V`; stable API IDs `N` | N | N | N | Context/usage N | Quota described as generous nhưng headers/reset/retry N | N |
| Groq | `https://api.groq.com/openai/v1`; OpenAI-compatible Chat/Responses `V` | `GET /models`, provider model IDs `V` | V | V; model-specific details apply | V; supported-model constraints, strict output không kết hợp stream/tool | Context/model metadata và response token usage V | RPD/TPM headers, remaining, reset durations, `retry-after` on 429 V; account quota balance N | 400/401/403/404/413/422/429/498/5xx documented V |
| OpenCode Go | `https://opencode.ai/inference/go`; Chat, Responses, Messages, Gemini translation `V` | `GET /inference/go/v1/models`; metadata/IDs V | V through native/translated protocol | Model metadata capabilities V | Model/protocol-specific V | Context/output/cost metadata and `opencode.allowance` V | `GET /inference/go/v1/usage`: rolling/weekly/monthly percent/status/resetsAt V; retry-after N | 401 invalid key, 403 entitlement and structured error V |
| OpenCode Zen | `https://opencode.ai/zen/v1`; model-native Chat/Responses/Messages endpoints V | Official model table and Console models API V | V through listed protocol | Model-specific metadata V | Model/protocol-specific V | Context/output/cost metadata via model list V | Credit balance/spend limits V; standardized quota headers/reset/retry N | Protocol/provider errors; unified complete code list N |
| OpenRouter | `https://openrouter.ai/api/v1`; OpenAI-compatible Chat/Responses V | `GET /api/v1/models`; slugs, context, pricing, supported parameters V | V | Model-specific V; unsupported routes may return 404 | Model/provider-specific V; strict enforcement varies | Context/pricing metadata V; token usage V | Free-model limits documented; 429/retry/reset semantics partly V via docs/upstream adapter; universal quota reset N | API errors documented/model-provider dependent V |

## Cost và entitlement

| Provider | Finding | Zero Cost Lock classification |
| :--- | :--- | :--- |
| Agnes AI | Không tìm thấy public inference pricing/entitlement contract cho Orbit | `Unknown` → block |
| ClinePass | Subscription $9.99/month, quota; additional processing fee có thể áp dụng | `PotentialOverage` hoặc `Unknown` → block cho đến khi owner xác nhận billing guard |
| Groq | Free tier có giới hạn; Developer là pay-as-you-go | Chỉ model/request có free eligibility hiện hành và verified mới `VerifiedFree`; Developer mặc định paid/block |
| OpenCode Go | Subscription-covered allowances; optional Extra Usage dùng Console credits khi hết allowance | Nếu Extra Usage chắc chắn off và entitlement verified: `VerifiedCoveredByPlan`; nếu không: `PotentialOverage` → block |
| OpenCode Zen | Pay-as-you-go credit balance; free models chỉ promotional/limited-time | Paid mặc định; free model chỉ `VerifiedFree` với evidence fresh theo model |
| OpenRouter | Paid token billing; free models có caps và có thể thay đổi | Paid/auto route block; chỉ exact `:free` model có fresh price=0 evidence mới eligible |

Free credits không phải permanent free. Subscription coverage không phải unlimited. Model free hiện tại không được cache như free vĩnh viễn.

## Quota policy

- `Available`: observation fresh và không có exhaustion/rate limit.
- `Exhausted`: provider xác nhận allowance/quota đã dùng hết.
- `RateLimited`: active limit, giữ retry/reset chỉ khi provider trả evidence.
- `Unknown`: không suy diễn thành unlimited hoặc exhausted.
- `Stale`: observation đã quá freshness threshold; không tái sử dụng reset timestamp.
- `UnknownQuotaPolicy::UserApproved` chỉ cho phép qua hard filter khi access authorized, terms allowed, cost eligible, không exhausted/rate-limited và user đã opt in.
- Không request thăm dò quota và không tự tạo reset timestamp.

## Adapter readiness

| Provider | Strategy | Upstream source liên quan | Status |
| :--- | :--- | :--- | :--- |
| Agnes AI | Blocked pending owner clarification/public API docs | Không có | `BLOCKED` |
| ClinePass | New authorized adapter hoặc adapt OpenAI protocol sau khi có endpoint docs | `crates/open_ai/` có thể tái dùng nếu protocol được xác nhận | `BLOCKED_PENDING_DOCUMENTATION` |
| Groq | Adapt existing OpenAI protocol implementation | `crates/open_ai/` | `READY_FOR_DESIGN`, chưa runtime verify |
| OpenCode Go | Reuse/adapt existing OpenCode provider | `crates/opencode/src/completion.rs`, `catalog.rs`, `opencode.rs` | `READY_FOR_DESIGN`, entitlement/quota mapping cần thêm |
| OpenCode Zen | Reuse/adapt existing OpenCode provider | `crates/opencode/` | `READY_FOR_DESIGN`, paid-by-default |
| OpenRouter | Reuse existing Zed provider | `crates/open_router/`, `crates/open_ai/` | `READY_FOR_DESIGN`, chưa runtime verify |

## Official sources

- Agnes Code: `https://agnescode.agnes-ai.com/`
- ClinePass: `https://cline.bot/product-hunt`
- Cline FAQ: `https://cline.bot/faq`
- Groq API Reference: `https://console.groq.com/docs/api-reference`
- Groq Rate Limits: `https://console.groq.com/docs/rate-limits`
- Groq Errors: `https://console.groq.com/docs/errors`
- Groq Billing FAQ: `https://console.groq.com/docs/billing-faqs`
- OpenCode Go: `https://opencode.ai/docs/console/go/`
- OpenCode Zen: `https://opencode.ai/docs/zen`
- OpenCode Models API: `https://opencode.ai/docs/console/api/models`
- OpenCode Providers API: `https://opencode.ai/docs/console/api/providers/`
- OpenRouter Developers: `https://openrouter.ai/developers`
- OpenRouter Models API: `https://openrouter.ai/docs/api/api-reference/models/get-models`
- OpenRouter Pricing: `https://openrouter.ai/pricing`
- OpenRouter Support/API specifications: `https://openrouter.ai/support/`

## Owner clarification

Agnes AI target cần Product Owner xác nhận: Orbit muốn tích hợp Agnes Code agent API, một Agnes-hosted model inference service chưa được public document, hay chỉ ACP interoperability. Không chọn contract dựa trên tên tương tự.