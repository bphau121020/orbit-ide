# SYSTEM_ARCHITECTURE — ARCH-002

## 1. Tổng quan kiến trúc

Orbit IDE là IDE native Windows, local-first, single-user, personal use only. Kiến trúc dựa trên local fork của Zed v1.31.0 (commit d62d34e7670e83f6972ce583a54530bab66e8d9e), giữ nguyên Cargo workspace và dependency graph của upstream tối đa, bổ sung các crate Orbit riêng cho AI Gateway, model routing, task queue, persistence và UI custom.

## 2. Thành phần hệ thống

| Nhóm | Thành phần | Nguồn | Trạng thái |
| :--- | :--- | :--- | :--- |
| Shell & Renderer | GPUI, gpui_windows, title bar, panels | Zed upstream (Apache-2.0) | KEEP / ADAPT |
| Editor | editor, multi_buffer, language, text, rope, syntax_theme, tree-sitter | Zed upstream (GPL-3.0-or-later) | KEEP / ADAPT |
| IDE tools | terminal, lsp, git, diagnostics, search | Zed upstream (GPL-3.0-or-later) | KEEP / ADAPT |
| Settings & Theme | settings, theme, keymap_editor | Zed upstream (GPL-3.0-or-later) | KEEP / ADAPT |
| AI/agent | language_models, agent, context_server, acp_thread, acp_tools | Zed upstream (GPL-3.0-or-later) | ADAPT / EXTEND |
| Orbit AI | orbit_ai, orbit_models, orbit_agent, orbit_tasks, orbit_store | Orbit new | NEW |
| Orbit UI | orbit_ui (custom panels, ModelTable, OrbCompanion, TaskBoard) | Orbit new | NEW |
| Persistence | db, sqlez | Zed upstream (GPL-3.0-or-later) | KEEP / ADAPT |
| Disabled | collab, livekit, remote, cloud_*, telemetry, auto_update | Zed upstream | DISABLE |

## 3. Hướng dữ liệu

```
User input -> GPUI event -> Orbit command handler
   -> AI Gateway -> Provider adapter -> Model API (network, background)
   -> Agent runtime -> Tool execution (file, terminal, MCP, local)
   -> Task queue -> Sequential scheduler -> Persistence (local SQLite/JSON)
   -> UI update -> GPUI render (main thread, event-driven)
```

## 4. Luồng chạy chính

- Khởi tạo: `orbit_main` -> Zed `zed::init(cx)` -> Orbit shell panels -> settings/theme load.
- AI request: User prompt -> orbit_ai gateway -> model routing -> provider adapter -> stream response -> agent runtime -> tool execution -> UI update.
- Task: User creates task -> task queue (sequential, max 1 running) -> agent session -> checkpoints -> persistence.

## 5. Giới hạn xác định (Unverified)

- Toàn bộ integration symbol từ Zed chưa được verify bằng compile (máy công ty thiếu toolchain).
- Dung lượng build artifacts, thời gian build chưa xác định (Estimated).
- Provider API capabilities (Agnes AI, ClinePass, OpenCode Go/Zen) chưa verify từ tài liệu chính thức (UNKNOWN).
