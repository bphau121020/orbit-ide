# ARCHITECTURE_OPTIONS — ARCH-001

Mục tiêu: chọn phương án xây dựng Orbit IDE native (Rust + GPUI) tối ưu, tận dụng tối đa tính năng Zed với ít công sức và rủi ro nhất. Không chốt quyết định cuối thay Product Owner; chỉ đánh giá và đề xuất.

## 1. Tam phương án

| Tiêu chí | A. Fork Zed và tùy biến | B. Tái sử dụng crate Zed + GPUI trong workspace riêng | C. Xây dựng từ đầu bằng Rust + GPUI |
| :--- | :--- | :--- | :--- |
| Mức độ kế thừa tính năng | Cao (toàn bộ IDE đã có: editor, terminal, LSP, tree-sitter, Git, collab, AI provider) | Trung bình–Cao (chọn crate cần: editor, workspace, project, language_models, agent, gpui...) | Thấp (không có sẵn gì) |
| Khả năng build Windows | Có (Zed có release Windows chính thức, gpui_windows, DirectX 11) | Có (giống A, chỉ build các crate chọn lọc) | Có (chi tiết tuỳ thiết kế) |
| Editor completeness | Đầy đủ (buffer, tree-sitter, syntax, multi-buffer) | Đầy đủ nếu giữ crate editor/multi_buffer/language | Chưa có, phải viết mới |
| GPU rendering | GPUI DirectX 11 (Windows) / Vulkan | GPUI DirectX 11 (Windows) | GPUI (tự triển khai backend) |
| Startup overhead | Cao (toàn bộ workspace, collab, telemetry, auto_update loaded) | Trung bình (feature gate / entry point tối thiểu, bớt crate không cần) | Thấp (tự kiểm soát) |
| Memory overhead | Cao | Trung bình | Thấp |
| Implementation effort | Trung bình (tách bỏ collab/cloud/telemetry, rebrand, sửa entry point) | Trung bình (gộp crate, viết wrapper Orbit, điều chỉnh GPUI component) | Rất cao (viết toàn bộ IDE) |
| AI integration flexibility | Trung bình (có language_models/agent nhưng coupled với collab/cloud) | Cao (tự cấu trúc AI Gateway, chọn provider crate) | Cao (tự thiết kế từ đầu) |
| Maintainability | Trung bình (dễ kéo upstream, nhưng diff lớn nếu tùy biến sâu) | Cao (workspace riêng, dễ kiểm soát dependency) | Cao (sở hữu toàn bộ, nhưng phải bảo trì hết) |
| Upstream compatibility | Cao (dễ rebase/pick commit) | Trung bình (crate API có thể thay đổi giữa revision) | Không áp dụng |
| Dependency complexity | Rất cao (255 crate, 1.813 package, nhiều native dependency) | Trung bình (chỉ crate cần thiết, có thể GPGP Apache-2.0 riêng) | Thấp (tự chọn) |
| Token/quota cost (coding agent) | Trung bình (đọc/source lớn, nhưng ít code mới) | Trung bình (cần hiểu crate API, viết wrapper) | Rất cao (viết nhiều code mới) |
| Rủi ro kỹ thuật | GPL-3.0-or-later trên 210 crate core; toolchain Windows thiếu; collab/cloud coupled | License boundary rõ (gpui Apache-2.0, core GPL); toolchain Windows thiếu | Thiết kế từ đầu, không có參考 implementation hoàn chỉnh |

## 2. Phân loại subsystem theo phương án đề xuất (B)

| Nhóm | Xử lý | Lý do |
| :--- | :--- | :--- |
| gpui, gpui_windows, gpui_platform | KEEP | Apache-2.0, render/DirectX 11 Windows, cơ sở UI native |
| editor, multi_buffer, language, text, rope, syntax_theme, tree-sitter | KEEP / ADAPT | Editor completeness cao, GPL nhưng Orbit không phân phối |
| workspace, project, project_panel, settings, theme, keymap_editor | KEEP / ADAPT | Quản lý dự án, cài đặt, theme, phím tắt sẵn có |
| terminal, lsp, git, diagnostics, search | KEEP / ADAPT | Terminal, LSP, Git, chẩn đoán, tìm kiếm cốt lõi IDE |
| notifications, command_palette, ui, component | KEEP / ADAPT | Thông báo, palette, thành phần UI |
| agent, agent_ui, agent_servers, agent_skills, acp_thread, acp_tools, context_server | EXTEND | Cơ sở AI Gateway, agent session, tool calling, context; cần mở rộng cho Orbit Gateway |
| language_models, open_ai, anthropic, open_router, ollama, lmstudio, opencode, groq* | ADAPT | Provider abstraction sẵn có; cần thêm adapter cho Agnes AI, ClinePass, OpenCode Go/Zen |
| collab, livekit_client, livekit_api, remote, remote_connection, remote_server | DISABLE | Không cần collaboration theo DEC-001 |
| telemetry, telemetry_events, hang_telemetry, miniprofiler_ui, etw_tracing, crashes, feedback | DISABLE | Không cần telemetry theo local-first |
| auto_update, auto_update_helper, auto_update_ui, github_releases, release_channel | DISABLE | Không cần auto update/distribution |
| client, cloud_api_client, cloud_api_types, cloud_llm_client, oauth_callback_server | DISABLE | Không cần cloud sync / account login |
| db, sqlez | KEEP | Persistence local (checkpoint, task queue, settings) |
| ext/extensions, extension_host, extension_api, extensions_ui | DEFER | Extensions không phải mục tiêu giai đoạn đầu |
| path, fs, collections, util, scheduler, sum_tree, watch | KEEP | Hệ thống file và util cốt lõi |

## 3. Đề xuất (chưa chốt, chờ Product Owner)

**Phương án B** là đề xuất: tái sử dụng crate Zed (GPL core + Apache-2.0 GPUI) trong Rust workspace riêng của Orbit, giữ entry point tối thiểu, feature gate/tắt subsystem không cần (collab, cloud, telemetry, auto_update).

- Lý do: kế thừa tối đa tính năng editor/terminal/LSP/AI provider của Zed, ít công sức hơn từ đầu, ít rủi ro hơn fork đầy đủ (dễ kiểm soát GPL boundary và build chỉ crate cần).
- Trade-off: vẫn cần toolchain Windows (MSVC + Windows SDK + CMake) hiện đang MISSING; cần duy trì bản graft crate khi Zed nâng cấp API.
- Điều kiện tiên quyết: Product Owner chọn phương án và xử lý build prerequisites (Visual Studio Build Tools, Windows SDK, rustup host MSVC, long path) trước ARCH-002.
