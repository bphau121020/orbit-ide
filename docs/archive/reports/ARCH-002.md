# ARCH-002 Report

## Status
PARTIAL

## Summary
Đã hoàn tất architecture specification cho Orbit IDE dựa trên quyết định Product Owner: Option A — Fork Zed v1.31.0 + Orbit crates, Rust + GPUI, Windows desktop, single-user, local-first, personal use only. Tạo 12 spec file, 1 task file, 1 báo cáo, cập nhật 6 file hiện có. Không triển khai production source, không build, không gọi API. Toàn bộ kết quả compile/runtime là DEFERRED_HOME.

## Approved Decisions
- Architecture: Option A — Fork Zed + Orbit crates
- Language: Rust, Native UI: GPUI
- Design Freeze: APPROVED v1.3.0 (Monolith Fluid Experience)
- Workflow: SOURCE_FIRST_BUILD_LATER
- Usage: PERSONAL_USE_ONLY, Distribution: NONE
- Target: Windows desktop, single-user, local-first
- Zed revision: v1.31.0 / d62d34e7670e83f6972ce583a54530bab66e8d9e (shallow clone tại d:\HAUBP\research\zed-v1.31.0)

## Workspace & Crate Architecture
7 crate Orbit đề xuất: orbit_core, orbit_ai, orbit_models, orbit_agent, orbit_tasks, orbit_store, orbit_ui. Giữ nguyên crate Zed (editor, multi_buffer, language, terminal, lsp, git, settings, theme, db, sqlez, gpui...). Hướng dependency rõ ràng, không circular. Async boundary: GPUI main thread UI, background task cho network/DB/tool. Error handling: anyhow/thiserror, không swallow silently.

## Upstream Integration
Local fork Zed v1.31.0 shallow clone, không sửa upstream. Integration points xác định: main.rs → zed::init(cx) (zed.rs:189), initialize_workspace (426), initialize_panels (774), initialize_agent_panel (877), init_reduce_motion (2087). License: 210 crate GPL-3.0-or-later (core), 37 crate Apache-2.0 (gpui*). Không hardcode path máy công ty.

## AI Gateway
Unified AI Gateway tái chọn abstraction `language_models` của Zed. Provider targets: Agnes AI, ClinePass, Groq, OpenCode Go, OpenCode Zen, OpenRouter. Chỉ `open_router` có crate Zed sẵn; Groq/Anthropic/OpenAI/Ollama/LMStudio/OpenCode có crate Zed; Agnes AI/ClinePass/OpenCode Go/Zen chưa có. Gateway chạy background task, không block UI. Provider chưa xác minh disabled by default. Không gọi API thật, không lưu API key thật.

## Provider Capability Matrix
Tất cả 10 provider được đánh giá UNKNOWN cho mọi trường (API official, auth, endpoint, protocol, model discovery, streaming, tool calling, context limit, usage metadata, quota metadata, rate limit, free tier, pricing, error semantics, terms) vì chưa verify từ tài liệu chính thức. Provider có crate Zed: open_router, anthropic, open_ai, ollama, lmstudio, opencode (VERIFIED crate tồn tại, capability chưa verify).

## Model Routing
Model registry orbit_models lưu: provider_id, model_id, display_name, capabilities, context_window, tool_calling, streaming, cost_classification, benchmark metadata, availability, quota_state, rate_limit_state, observed_tps, observed_ttft, last_updated. Phân biệt provider-reported, locally observed, benchmark, estimated. Zero Cost Lock mặc định bật. Routing pipeline 10 bước. Trạng thái chờ: WAITING_FOR_QUOTA, WAITING_FOR_PROVIDER, WAITING_FOR_USER. Không retry vô hạn.

## Agent Runtime
Tái sử dụng agent runtime Zed: agent, acp_thread, acp_tools, agent_servers, context_server. Integration points: session lifecycle, context collection, prompt construction, file/symbol selection, tool execution, file editing, terminal execution, MCP, skills, user approval, cancellation, checkpoints. Token optimization: context budget, relevant file selection, incremental context, tool output truncation, structured summaries, conversation compaction, prompt caching nếu hỗ trợ. Không lưu chain-of-thought làm checkpoint.

## Failover & Recovery
State machine: Active request → Streaming → Rate limited → Quota exhausted → Provider unavailable → Timeout → Cancellation → Checkpoint saved → Model switching → Resuming → Waiting for user → Completed → Failed. Không giả định provider hỗ trợ resume streaming. Không replay terminal/file mutation đã thực hiện nếu chưa xác minh trạng thái. Không cam kết exactly-once cho external side effects nếu không có cơ chế đảm bảo.

## Task Queue
Task lifecycle: BACKLOG, READY, RUNNING, WAITING_APPROVAL, WAITING_QUOTA, PAUSED, FAILED, COMPLETED, CANCELLED. Tối đa 1 coding task active. Phân biệt task state và agent request state. UI không trực tiếp quyết định business state.

## Persistence & Security
Ưu tiên db/sqlez của Zed. Persistence cho settings, provider config, model metadata, quota observations, agent session, task queue, checkpoints, notification history, workspace layout, localization preferences. Không lưu API key plaintext. Ưu tiên Windows Credential Manager. Local-first: DISABLE collab, cloud sync, account, telemetry ra ngoài, crash reporting, auto update, remote collaboration, release distribution. Giữ local diagnostics.
## Unverified Assumptions
- Crate boundaries orbit_* chưa compile thử (máy công ty thiếu toolchain).
- Tương thích version orbit crates vs Zed workspace chưa verify bằng cargo metadata.
- db/sqlez API chưa deep inspect từ source local.
- Trait LanguageModel của Zed chưa deep inspect từ source.
- ACP protocol chi tiết chưa deep inspect.
- MCP client có sẵn trong Zed chưa xác minh.
- Dung lượng build artifacts, thời gian build chưa xác định (Estimated).
- M0 build chưa thử.

## Risks
- Toolchain Windows thiếu (MSVC, Windows SDK, CMake, host MSVC, long path) chặn build thử trên máy công ty.
- 210 crate core GPL-3.0-or-later → phải quyết định phân phối/license trước code native.
- Provider Agnes AI, ClinePass, OpenCode Go/Zen chưa có crate và chưa xác minh quota/tool calling.
- GPL core coupled với collab/cloud cần tách cẩn thận.
- Không có bằng chứng build thành công chưa.

## Decisions Required
1. Product Owner xác nhận Option A (đã quyết định, chỉ cần ghi nhận).
2. Xác định license/GPL boundary cho Orbit (phân phối hay không).
3. Xử lý build prerequisites tại máy nhà (Visual Studio Build Tools, Windows SDK, rustup host MSVC, long path).
4. Xác định danh sách provider AI và xác minh quota/tool calling trong giai đoạn sau.

## Blockers
- Chuỗi native build toolchain thiếu trên máy công ty → không thể chạy cargo build/cargo check.
- Không có native binary để verify runtime.

## Next Task
CORE-001 — Orbit Fork Foundation (chỉ bắt đầu sau khi Product Owner review spec và xử lý build prerequisites).


## Native UI
Ánh xạ 7 vùng (TitleBar, ActivityBar, Sidebar, MainStage, BottomPanel, AgentPanel, StatusBar, CommandPalette) sang gpui/crate Zed. Design tokens từ DESIGN_TOKENS.json v1.3.0 (motion 300ms, reducedMotion 0ms). Component Zed tái sử dụng: button/input/select/badge/switch, DataTable, Modal focus trap, ActivityTimeline. Component Orbit mới: TaskBoard, ModelTable/ModelDetail, OrbCompanion, WorkspaceModePicker, ProviderManager, SkillManager. Không triển khai UI trong task này.

## Performance Strategy
Không block UI thread. Tái sử dụng async runtime upstream. Bounded channels, streaming backpressure, batch UI updates, event-driven, virtualized lists, lazy init, bounded caches, cancellation propagation, cleanup subscriptions. Không continuous polling. Performance baseline plan định nghĩa nhưng chưa đo (DEFERRED_HOME).

## Implementation Roadmap
6 milestone: M0 Fork Foundation, M1 Native Shell & Editor, M2 AI Gateway Vertical Slice, M3 Model Intelligence & Routing, M4 Agent Integration & Task Queue, M5 Native Experience, M6 Optimization & Daily Driver. Mỗi milestone có scope, dependencies, source changes, acceptance criteria, static verification, deferred compilation/runtime, rollback, home gate. M0 phải build xác minh tại nhà trước khi mở rộng.

## Home Verification Queue
Cập nhật BUILD_VERIFICATION_QUEUE.md với mục ARCH-002: ENV, CORE, AI, AGENT, TASK, UI, PERF. Tất cả DEFERRED_HOME.

## Source Evidence
Zed v1.31.0 shallow clone tại d:\HAUBP\research\zed-v1.31.0 (127 MB, 255 crate, 1.986 file .rs, ~1.86M dòng). Commit SHA d62d34e7670e83f6972ce583a54530bab66e8d9e. Manifest crate đã đọc: gpui (Apache-2.0), editor/language_models/agent/context_server/workspace/project/terminal/git/settings/theme (GPL-3.0-or-later). Entry point zed::init(cx) tại zed.rs:189.
