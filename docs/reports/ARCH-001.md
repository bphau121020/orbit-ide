# ARCH-001 Report

## Status
PARTIAL

## Summary
Đã audit môi trường Windows thực tế, khảo sát source Zed v1.31.0 (255 crate, GPL core + Apache-2.0 GPUI), mapping 30 subsystem, so sánh 3 phương án kiến trúc và đề xuất phương án B (tái sử dụng crate Zed + GPUI trong workspace Orbit). Môi trường thiếu toàn bộ chuỗi native build toolchain (MSVC, Windows SDK, CMake, host toolchain MSVC, long path) nên chưa thể build thử. Chưa triển khai source Orbit, chưa chốt quyết định cuối thay Product Owner.

## Environment
Windows 11 Pro build 26300, Dell Tower ECT1250, Intel Core Ultra 7 265 (20 core/20 thread, 2.4 GHz), RAM 16 GB, GPU Intel iGPU driver 32.0.101.8991 (DirectX 11 sẵn sàng), Vulkan 1.4 loader có sẵn (không dùng renderer hiện tại), Disk C: 279 GB trống + D: 439 GB trống. rustc/cargo/rustup 1.100.1 nhưng default host GNU (INCOMPATIBLE, Zed yêu cầu MSVC). Thiếu: Visual Studio Build Tools, Windows SDK ≥ 10.0.20348, cl.exe/link.exe/rc.exe, CMake, LongPathsEnabled. Git, PowerShell, Node.js, Python có sẵn.

## Upstream Source
github.com/zed-industries/zed, tag v1.31.0, commit d62d34e7670e83f6972ce583a54530bab66e8d9e. Shallow clone tại d:\HAUBP\research\zed-v1.31.0 (ngoài project, không ghi đè Orbit). 127 MB, 255 crate, 1.986 file .rs, ~1.86M dòng, 1.813 package Cargo.lock. rust-toolchain.toml pin channel 1.100.0. License: 210 crate GPL-3.0-or-later (core), 37 crate Apache-2.0 (gpui* etc.). gpui là Apache-2.0, 0 dependency GPL → có thể tách GPUI sang workspace riêng.
## Zed Architecture
Entry point: crates/zed/src/main.rs → zed::init(cx) (crates/zed/src/zed.rs:189). Các subsystem quan trọng đã mapping: gpui (render/window), editor/multi_buffer/language (editor), workspace/project/project_panel (dự án), terminal/lsp/git/diagnostics/search (công cụ IDE), settings/theme/keymap_editor/command_palette/notifications/ui/component (shell), language_models/agent/context_server/agent_ui/acp_thread/acp_tools/agent_skills (AI/agent), db/sqlez (persistence), collab/livekit/remote/cloud*/telemetry/auto_update/* (đề xuất DISABLE theo local-first).

## Architecture Comparison
| Tiêu chí | A Fork Zed | B Zed crate + GPUI workspace riêng | C Từ đầu Rust + GPUI |
| :--- | :--- | :--- | :--- |
| Kế thừa tính năng | Cao | Trung bình–Cao | Thấp |
| Build Windows | Có | Có | Có |
| Editor completeness | Đầy đủ | Đầy đủ (nếu giữ editor) | Chưa có |
| GPU rendering | GPUI DX11 | GPUI DX11 | GPUI tự triển khai |
| Implementation effort | Trung bình | Trung bình | Rất cao |
| Dependency complexity | Rất cao | Trung bình | Thấp |
| Rủi ro kỹ thuật | GPL core, coupled collab/cloud | License boundary rõ, toolchain thiếu | Thiết kế từ đầu |

## Recommended Approach
Phương án B: tái sử dụng crate Zed (GPL core + Apache-2.0 GPUI) trong Rust workspace riêng của Orbit, giữ entry point tối thiểu, feature gate/tắt subsystem không cần (collab, cloud, telemetry, auto_update). Lý do: kế thừa tối đa tính năng editor/terminal/LSP/AI provider của Zed, ít công sức và rủi ro hơn từ đầu, dễ kiểm soát GPL boundary. Trade-off: cần toolchain Windows trước khi build thử; phải duy trì graft crate khi Zed nâng cấp API. Chưa chốt cuối, chờ Product Owner.

## Native UI Mapping
Ánh xạ 7 vùng (TitleBar, ActivityBar, Sidebar, MainStage, BottomPanel, AgentPanel, StatusBar, CommandPalette) sang gpui/crate Zed tương ứng. DESIGN_TOKENS.json v1.3.0 (màu, typography, radius 4–12px, spacing, motion 300ms, reducedMotion 0ms) ánh xạ sang gpui theme/style. Component Zed tái sử dụng: button/input/select/badge/switch, DataTable, Modal focus trap, ActivityTimeline, task board và model table là mới (Orbit domain). Không giả định GPUI hỗ trợ CSS.

## AI Integration Points
Zed có language_models (provider abstraction), open_ai/anthropic/open_router/ollama/lmstudio/opencode..., agent/acp_thread/agent_servers (phiên agent), acp_tools/agent_skills (tool calling), context_server (context), terminal (lệnh), editor (sửa file), checkpoints, cancellation. Provider targets Orbit: Agnes AI, ClinePass, Groq, OpenCode Go, OpenCode Zen, OpenRouter. Chỉ open_router có crate Zed sẵn; chưa gọi API thật, chưa yêu cầu key, không giả định mọi provider có quota/tool calling/OpenAI-compatible.

## Local-first Reduction
Đề xuất DISABLE: collab, livekit_client/livekit_api, remote/remote_connection/remote_server, client/cloud_api_*/cloud_llm_client/oauth_callback_server, telemetry/telemetry_events/hang_telemetry/miniprofiler_ui/etw_tracing/crashes/feedback, auto_update/auto_update_helper/auto_update_ui/github_releases/release_channel. Giữ KEEP/ADAPT: editor, terminal, workspace, git, lsp, extensions (DEFER), settings, theme, db/sqlez, agent/agent_ui, language_models.


## Build Feasibility
Source v1.31.0 hợp lệ, hỗ trợ Windows (gpui_windows, release Windows chính thức). Manifest hợp lệ. Toolchain pin 1.100.0; máy có 1.100.1 GNU (không tương thích host MSVC). Thiếu MSVC, Windows SDK, cl/link/rc, CMake, long path. Chưa build → kết quả Estimated/Not tested. Build hiện BLOCKED bởi toolchain hệ thống, không phải kiến trúc.

## Performance Baseline Plan
Đề xuất đo trên native Orbit cùng revision/máy nếu có thể: cold startup, warm startup, idle RAM, idle CPU, editor typing latency, scroll frame time, file opening, workspace switching, terminal responsiveness, large project handling, AI streaming UI, notification animation, Orb lifecycle. Không đưa số liệu giả định làm benchmark thực tế.

## Verification Debt
13 khoản nợ từ UI-005-QA (keyboard navigation, focus trap, accessible names, localization, font scaling, text overflow, notification lifecycle, Orb lifecycle, reduced motion, workspace persistence, agent draft persistence, runtime regression, idle performance) đã ánh xạ sang subsystem native. Tất cả trạng thái NOT_STARTED, không đánh dấu PASS chưa chạy.

## Risks
- Toolchain Windows thiếu (MSVC, Windows SDK, CMake, host MSVC, long path) chặn build thử.
- 210 crate core GPL-3.0-or-later → phải quyết định phân phối/license trước code native.
- Provider target (Agnes AI, ClinePass, OpenCode Go/Zen) chưa có crate và chưa xác minh quota/tool calling.
- GPL core coupled với collab/cloud cần tách cẩn thận.
- Không có bằng chứng build thành công chưa.

## Decisions Required
1. Product Owner chọn phương án kiến trúc (đề xuất B).
2. Xác địnhlicense/GPL boundary cho Orbit (phân phối hay không).
3. Xử lý build prerequisites (cài Visual Studio Build Tools, Windows SDK, rustup host MSVC, bật long path) — không tự cài trong task này.
4. Xác định danh sách provider AI và xác minh quota/tool calling trong ARCH-002.

## Blockers
- Chuỗi native build toolchain thiếu trên máy hiện tại → không thể chạy cargo build/cargo check để verify Zed/Orbit build.
- Chưa có quyết định cuối phương án kiến trúc từ Product Owner.

## Next Task
ARCH-002 — Orbit Architecture & Technical Specification (chỉ bắt đầu sau khi Product Owner chọn phương án kiến trúc và xử lý build prerequisites).
