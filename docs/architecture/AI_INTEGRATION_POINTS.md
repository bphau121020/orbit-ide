# AI_INTEGRATION_POINTS — ARCH-001

Nghiên cứu integration points hiện có trong Zed cho AI/agent và đánh giá khả năng tích hợp các module Orbit dự kiến (Unified AI Gateway, Provider adapters, Model registry, ...). Chưa gọi API thật, chưa yêu cầu API key.

## 1. Integration points có sẵn trong Zed (v1.31.0)

| Vùng | Crate/module thực tế | Source path | Vai trò |
| :--- | :--- | :--- | :--- |
| Model provider abstraction | `language_models` | `crates/language_models/src/language_models.rs` | Abstraction nền tảng cho gọi model |
| Provider implementations | `open_ai`, `anthropic`, `open_router`, `ollama`, `lmstudio`, `opencode`, `bedrock`, `deepseek`, `google_ai`, `codestral`, `mistral` | `crates/<provider>/` | Provider cụ thể |
| Language model trait | `language_model_core` / `language_models` | `crates/language_model_core/`, `crates/language_models/` | Trait gửi request/stream phản hồi |
| Agent session | `agent`, `acp_thread`, `agent_servers` | `crates/agent/src/agent.rs`, `crates/acp_thread/` | Phiên agent, ACP (Agent Client Protocol) |
| Tool calling | `acp_tools`, `agent_skills` | `crates/acp_tools/`, `crates/agent_skills/` | Công cụ agent có thể gọi |
| File editing | `editor`, `multi_buffer`, `language` | `crates/editor/src/editor.rs` | Sửa buffer qua AI |
| Terminal execution | `terminal` | `crates/terminal/` | Chạy lệnh qua PTY |
| Context selection | `context_server` | `crates/context_server/src/context_server.rs` | Truyền ngữ cảnh cho model |
| Checkpoints | `agent` (checkpoint) | `crates/agent/` | Lưu điểm khôi phục phiên |
| MCP | `agent_skills`, `mcp` (nếu có) | `crates/agent_skills/` | Kết nối MCP server |
| Cancellation | `language_models` (cancel request) | `crates/language_models/` | Hủy yêu cầu stream |
| Error handling | `language_models`, `agent` | `crates/language_models/`, `crates/agent/` | Xử lý lỗi provider |
| Streaming | `language_models` streaming response | `crates/language_models/` | Phản hồi streaming |

Nguồn: manifest crate đã đọc (language_models, agent, context_server) và danh sách crate provider trong `crates/`.

## 2. Provider targets ban đầu (Orbit)

| Provider | Có crate Zed | OpenAI-compatible | Quota/usage metadata | Tool calling | Ghi chú |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Agnes AI | Chưa có | UNKNOWN | UNKNOWN | UNKNOWN | Cần nghiên cứu sâu ARCH-002 |
| ClinePass | Chưa có | UNKNOWN | UNKNOWN | UNKNOWN | Cần nghiên cứu sâu ARCH-002 |
| Groq | Chưa có | Có (thường) | Có header | Có | Cần xác minh crate |
| OpenCode Go | Chưa có | UNKNOWN | UNKNOWN | UNKNOWN | Cần nghiên cứu sâu ARCH-002 |
| OpenCode Zen | Chưa có | UNKNOWN | UNKNOWN | UNKNOWN | Cần nghiên cứu sâu ARCH-002 |
| OpenRouter | `open_router` | Có | Có | Có | Có sẵn crate Zed |

Không giả định mọi provider có quota endpoint, usage metadata, tool calling hoặc OpenAI-compatible API. Không giả định mọi model miễn phí.

## 3. Module Orbit dự kiến và integration point tương ứng

| Module Orbit | Integration point Zed | Crate/Zed source | Hành động |
| :--- | :--- | :--- | :--- |
| Unified AI Gateway | `language_models` + provider crates | `crates/language_models/` | ADAPT (wrapper/router) |
| Provider adapters | `open_ai`, `anthropic`, `open_router`, ... | `crates/<provider>/` | ADAPT + thêm Agnes AI, ClinePass, OpenCode |
| Model registry | `language_models` model list | `crates/language_models/` | EXTEND (thêm model Orbit) |
| Coding benchmark registry | — | — | NEW |
| Quota tracker | Provider usage headers (nếu có) | `crates/<provider>/` | EXTEND (không đảm bảo mọi provider có) |
| TPS/TTFT measurement | `language_models` streaming | `crates/language_models/` | EXTEND |
| Model ranking | — | — | NEW |
| Zero Cost Lock | Zed status bar + settings | `crates/settings/`, `crates/zed/` | ADAPT |
| Smart routing | `language_models` routing | `crates/language_models/` | EXTEND |
| Automatic failover | `language_models` failover (nếu có) | `crates/language_models/` | EXTEND |
| Sequential Task Queue | `agent` / task queue | `crates/agent/`, `crates/task/` | ADAPT |
| Context optimization | `context_server` | `crates/context_server/` | ADAPT |
| AI Observatory | `miniprofiler_ui`, telemetry (tắt) | `crates/miniprofiler_ui/` | ADAPT (dùng local, không gửi cloud) |

## 4. Khoảng trống cần nghiên cứu sâu trong ARCH-002

- Trait `LanguageModel` chính xác (tên phương thức, request/response struct, streaming API, cancel mechanism).
- Cách `context_server` truyền context và giới hạn kích thước.
- Cơ chế checkpoint và khôi phục phiên agent trong `agent`.
- Cách `acp_tools` / `agent_skills` đăng ký và gọi tool.
- Kết nối MCP client (nếu có crate `mcp` hay qua `agent_skills`).
- Provider-specific quota endpoint và usage metadata (đặc biệt OpenRouter, Groq, Agnes AI, ClinePass, OpenCode).
