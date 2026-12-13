# AI_GATEWAY_SPEC — ARCH-002

## REBUILD-002 domain boundary

`orbit_core` và `orbit_models` hiện đã có reconstructed source và targeted Cargo verification trong full workspace. Domain layer cung cấp policy getters, composite model identity, registry, routing decision, usage/performance evidence, quota/rate-limit observations và Observatory read model.

Domain layer không gửi request, không sở hữu credential, không parse provider protocol, không persistence và không tự retry/poll. Gateway tương lai phải revalidate access, terms, cost, quota và freshness ngay trước dispatch; provider runtime integration vẫn chưa được verify.

## UI-007 conversation boundary

The AI Gateway serves both the IDE conversation surface and the standalone Agent CLI through one runtime-neutral contract. A conversation session is a bounded ordered history of user messages, assistant responses, structured tool-activity summaries, follow-ups and checkpoint references. The gateway returns typed stream events; presentation layers render them but do not execute tools or infer authorization from message content.

Mode semantics are `Ask` (answer-focused), `Agent` (default, may propose typed tools after permission revalidation), `Plan` (persist a plan without execution by default) and `Queue` (explicitly enqueue optional orchestration). Session resume, stop and retry preserve task/attempt identity rules from `AGENT_RUNTIME_SPEC.md`; retry creates a new attempt and never replays an uncertain side effect.

Change review is a local read model sourced from journal/checkpoint evidence: path, file status, additions, deletions, origin classification, inline excerpt and undo scope. Git status/history and remote connectivity are separate observations. The gateway must never report commit/push unless an explicit future command produces confirmed evidence. Prototype-only synthetic events must be visibly labeled and cannot be treated as provider usage or repository state.

## 1. Mục đích

Unified AI Gateway thống nhất việc gọi language model qua nhiều provider, tái chọn abstraction hiện có của Zed (`language_models`). Gateway chạy trên background task, không block UI thread.

## 2. Kiến trúc gateway

| Thành phần | Nguồn | Vai trò |
| :--- | :--- | :--- |
| `language_models` | Zed upstream (`crates/language_models/`) | Abstraction nền tảng gọi model |
| Provider crates | `open_ai`, `anthropic`, `open_router`, `ollama`, `lmstudio`, `opencode`, `bedrock`, `deepseek`, `google_ai`, `codestral`, `mistral` | Provider cụ thể |
| `orbit_ai` | Orbit new | Wrapper/router xung quanh `language_models` |

## 3. Provider targets chính thức

| Provider ID | Provider | Research status | Adapter direction |
| :--- | :--- | :--- | :--- |
| `agnes-ai` | Agnes AI | Product identity verified; inference contract `NEEDS_OWNER_CLARIFICATION` | Blocked |
| `clinepass` | ClinePass | Third-party API-key access verified; endpoint/protocol docs unknown | Blocked pending docs |
| `groq` | Groq | Public API verified | Adapt `open_ai` protocol |
| `opencode-go` | OpenCode Go | Subscription API, models và usage endpoint verified | Adapt/reuse `opencode` |
| `opencode-zen` | OpenCode Zen | Pay-as-you-go APIs verified | Adapt/reuse `opencode` |
| `openrouter` | OpenRouter | Public API verified | Reuse `open_router` |

Anthropic, OpenAI, Ollama và LMStudio vẫn là upstream Zed providers nhưng không thuộc sáu target chính thức của Orbit. Không xóa upstream crates.

## 4. Provider capability matrix

Nguồn chi tiết, ngày kiểm tra, capability status, pricing/quota và adapter readiness nằm tại `docs/architecture/PROVIDER_CAPABILITY_MATRIX.md`.

Tất cả provider vẫn disabled by default cho đến khi authorized access, terms và cost eligibility của cấu hình người dùng được xác minh. Research verification không phải runtime integration verification.

## 5. Gateway API (proposed, chưa verify)

| Method | Mô tả | Loại |
| :--- | :--- | :--- |
| `send_request(model, messages, tools, options)` | Gửi request stream | Proposed Orbit API |
| `cancel_request(request_id)` | Hủy request | Proposed Orbit API |
| `list_models(provider)` | Liệt kê model | Proposed Orbit API |
| `get_quota(provider)` | Xem quota | Proposed Orbit API |

Không trình bày API trên như đã tồn tại trong Zed.

## 6. Ràng buộc

- Không gọi API thật.
- Không yêu cầu hoặc lưu API key thật.
- Không giả định mọi provider dùng OpenAI-compatible API.
- Không reverse-engineer private endpoint.
- Không vượt rate limit, quota hoặc access restrictions.
- Provider chưa xác minh phải disabled by default.
- Subscription app access không tự động cấp quyền API cho Orbit.
- OpenCode Go và OpenCode Zen là hai provider identity riêng vì entitlement, pricing và quota khác nhau.

## 7. Unverified assumptions

- Trait `LanguageModel` của Zed chưa deep inspect từ source local (cần kiểm tra manifest và source trong ARCH-002 follow-up).
- Provider adapter chưa viết (chưa compile).
