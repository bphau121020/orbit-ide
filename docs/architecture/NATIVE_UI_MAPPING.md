# NATIVE_UI_MAPPING — ARCH-001

Ánh xạ Monolith Fluid Experience v1.3.0 (Design Freeze, NATIVE_HANDOFF.md, DESIGN_TOKENS.json v1.3.0) sang GPUI / crate Zed. Không giả định GPUI hỗ trợ trực tiếp CSS hoặc toàn bộ hiệu ứng prototype HTML. Không triển khai UI trong task này.

## 1. Bố cục 7 vùng (shell hierarchy)

| Vùng Orbit (NATIVE_HANDOFF) | Kích thước | Thành phần Zed/GPUI có thể tái sử dụng | Crate/module nguồn | Trạng thái |
| :--- | :--- | :--- | :--- | :--- |
| TitleBar | Height 38px, fixed | Zed title bar (workspace title, palette trigger, layout toggles) | crates/zed/src/zed.rs (`initialize_panels`, panes) | ADAPT |
| ActivityBar | Width 44px, fixed | Zed sidebar / activity bar | crates/sidebar/, crates/project_panel/ | ADAPT |
| Sidebar | Default 240px, Min 180, Max 420 | Zed project_panel + sidebar (Explorer / Search) | crates/project_panel/, crates/sidebar/, crates/search/ | ADAPT |
| MainStage | flex:1, Min 260 | Zed editor multi-tab (TabBar, EditorPane) | crates/editor/, crates/multi_buffer/, crates/tab_switcher/ | KEEP / ADAPT |
| BottomPanel | Default 200px, Min 120, Max 480 | Zed bottom panel (Terminal / Problems / Git) | crates/terminal/, crates/diagnostics/, crates/git_ui/ | KEEP / ADAPT |
| AgentPanel | Default 360px, Min 280, Max 640, radius 10px | Zed AgentPanel (multi-session timeline & composer) | crates/agent_ui::AgentPanel | EXTEND |
| StatusBar | Height 26px, fixed | Zed status bar (branch, Zero Cost Lock, model, telemetry) | crates/zed/src/zed.rs status bar | ADAPT |
| CommandPalette | Width 620px, top 68px, radius 12px | Zed CommandPalette (modal overlay) | crates/command_palette/ | KEEP / ADAPT |

Resize/collapse: Zed đã có `ResizeHandle`, double-click reset, phím `Ctrl+B` (Sidebar), `` Ctrl+` `` (BottomPanel), `Ctrl+Shift+A` (AgentPanel) → KEEP, ánh xạ sang phím Orbit.

## 2. Design token & kiểu dáng

| Token nhóm | Giá trị (DESIGN_TOKENS.json v1.3.0) | Ánh xạ GPUI/Zed | Crate | Ghi chú |
| :--- | :--- | :--- | :--- | :--- |
| Màu nền | canvas #141416, surface #19191C, elevated #1F1F22, interactive #27272B | `gpui::colors` / `Theme` | crates/theme/, crates/gpui/ | ADAPT (đọc JSON hoặc hardcode mapping) |
| Viền | default #303035, interactive #737373, focus #E4E4E7 | border styles gpui | crates/gpui/, crates/ui/ | ADAPT |
| Văn bản | primary #E4E4E7, secondary #A1A1AA, muted #92929C, disabled #5C5C66 | gpui text styling | crates/gpui/, crates/ui/ | ADAPT |
| Trạng thái | success #4ADE80, warning #FBBF24, error #F87171, info #60A5FA | status colors | crates/theme/, crates/ui/ | ADAPT |
| Typography UI | Inter Variable / Segoe UI, 20/14/12/13/12.5/11.5px | gpui font family/size | crates/gpui/ | ADAPT (font Windows: Segoe UI) |
| Typography Mono | JetBrains Mono / Cascadia Code / Consolas, editor 13.5px, terminal 12.5px | gpui font | crates/gpui/, crates/editor/ | ADAPT |
| fontScale | 0.9–1.5 | scaling factor gpui | crates/theme/, crates/settings/ | ADAPT |
| Radius | small 4px, control 6px, input 8px, card 10px, modal 12px | gpui border-radius | crates/gpui/ | ADAPT |
| Spacing | 2px–32px | gpui padding/margin | crates/gpui/, crates/ui/ | ADAPT |
| Motion (v1.3.0) | standard 300ms, press/hover/tab/dropdown/tooltip/palette/modal 300ms, reducedMotion 0ms | gpui animation, `init_reduce_motion` (zed.rs:2087) | crates/gpui/, crates/zed/ | ADAPT (ghi đè 80–180ms của v1.2.0 lên 300ms v1.3.0) |

Lưu ý motion: DESIGN_TOKENS.json v1.3.0 quy định `standard: 300ms` cho tất cả transition, khác v1.2.0 (80–180ms). Native phải tuân v1.3.0 và hỗ trợ `reducedMotion = 0ms` theo OS `prefers-reduced-motion`.

## 3. Component cần triển khai / tái sử dụng

| Component | Tái sử dụng Zed | Phát triển riêng Orbit | Ghi chú |
| :--- | :--- | :--- | :--- |
| Button (Primary/Secondary/Ghost/Danger) | crates/ui/, crates/component/ | — | KEEP / ADAPT |
| Input, Select, Badge, Switch | crates/ui/ | — | KEEP / ADAPT |
| DataTable (tabular-nums), SimpleBar/Sparkline | crates/tabular_data_preview/, crates/ui/ | Sparkline có thể viết轻 | ADAPT |
| Modal (focus trap) | crates/command_palette/, gpui modal | — | KEEP |
| ActivityTimeline | crates/agent_ui/ | — | KEEP / ADAPT |
| TaskBoard (Kanban + List) | — | Có (prototype-only, chưa có trong Zed core) | NEW |
| ModelTable / ModelDetail | — | Có (Model Intelligence là Orbit domain) | NEW |
| OrbCompanion | — | Có (Orbit-specific, không gọi API) | NEW |
| NotificationCenter / Toast | crates/notifications/ | — | KEEP / ADAPT |
| WorkspaceModePicker | — | Có (Orbit domain) | NEW |
| ProviderManager / SkillManager | — | Có (Orbit domain) | NEW |

## 4. Tương tác bàn phím & accessibility

| Tương tác Orbit | Ánh xạ Zed/GPUI | Crate | Trạng thái |
| :--- | :--- | :--- | :--- |
| Focus ring #EDEDED khi điều hướng bàn phím | gpui focus ring | crates/gpui/ | ADAPT |
| F6 / Shift+F6 luân chuyển vùng | Zed shell navigation | crates/zed/ | ADAPT |
| Phím mũi tên trong tree/table/palette/timeline | gpui navigation | crates/gpui/, crates/ui/ | KEEP |
| Alt+Up/Down reorder task | — | NEW (Orbit domain) | NEW |
| Arrow trên separator resize panel | Zed ResizeHandle | crates/zed/ | KEEP |
| Modal trap focus & khôi phục focus | command_palette modal | crates/command_palette/, gpui | KEEP |
| Không chỉ màu (kèm text/icon) | Quy tắc thiết kế | — | Quy tắc Orbit |

## 5. Kết quả mapping

- **Tái sử dụng trực tiếp từ Zed**: gpui (render/window/input), editor/multi_buffer/language (editor), terminal (PTY), lsp, git, settings, theme, command_palette, notifications, agent_ui (AgentPanel/ActivityTimeline), workspace/project/project_panel.
- **Phát triển riêng Orbit**: TaskBoard, ModelTable/ModelDetail, OrbCompanion, WorkspaceModePicker, ProviderManager, SkillManager, AI Gateway (router/failover/quota).
- **Không giả định**: GPUI không hỗ trợ CSS; toàn bộ hiệu ứng prototype HTML phải viết lại bằng gpui widget/style; không chốt module Rust trước khi ARCH-001 xong.
