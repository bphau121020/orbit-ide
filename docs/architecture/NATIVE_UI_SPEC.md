# NATIVE_UI_SPEC — ARCH-002

## 1. Mục đích

Ánh xạ Monolith Fluid Experience v1.3.0 (Design Freeze APPROVED) sang GPUI thực tế. Không triển khai UI trong task này.

## 2. Bố cục 7 vùng

| Vùng | Kích thước | Thành phần Zed có thể tái sử dụng | Crate nguồn | Trạng thái |
| :--- | :--- | :--- | :--- | :--- |
| TitleBar | Height 38px, fixed | Zed title bar | crates/zed/src/zed.rs | ADAPT |
| ActivityBar | Width 44px, fixed | Zed sidebar | crates/sidebar/, crates/project_panel/ | ADAPT |
| Sidebar | Default 240px, Min 180, Max 420 | Zed project_panel + sidebar | crates/project_panel/, crates/sidebar/, crates/search/ | ADAPT |
| MainStage | flex:1, Min 260 | Zed editor multi-tab | crates/editor/, crates/multi_buffer/, crates/tab_switcher/ | KEEP / ADAPT |
| BottomPanel | Default 200px, Min 120, Max 480 | Zed bottom panel | crates/terminal/, crates/diagnostics/, crates/git_ui/ | KEEP / ADAPT |
| AgentPanel | Default 360px, Min 280, Max 640, radius 10px | Zed AgentPanel | crates/agent_ui::AgentPanel | EXTEND |
| StatusBar | Height 26px, fixed | Zed status bar | crates/zed/src/zed.rs | ADAPT |
| CommandPalette | Width 620px, top 68px, radius 12px | Zed CommandPalette | crates/command_palette/ | KEEP / ADAPT |

## 3. Design tokens (DESIGN_TOKENS.json v1.3.0)

| Nhóm | Giá trị | Ánh xạ GPUI |
| :--- | :--- | :--- |
| Màu nền | canvas #141416, surface #19191C, elevated #1F1F22, interactive #27272B | gpui colors / Theme |
| Viền | default #303035, interactive #737373, focus #E4E4E7 | gpui border |
| Văn bản | primary #E4E4E7, secondary #A1A1AA, muted #92929C, disabled #5C5C66 | gpui text |
| Trạng thái | success #4ADE80, warning #FBBF24, error #F87171, info #60A5FA | status colors |
| Typography UI | Inter / Segoe UI, 20/14/12/13/12.5/11.5px | gpui font |
| Typography Mono | JetBrains Mono / Cascadia Code / Consolas, editor 13.5px, terminal 12.5px | gpui font |
| fontScale | 0.9–1.5 | scaling factor |
| Radius | 4/6/8/10/12px | gpui border-radius |
| Spacing | 2px–32px | gpui padding/margin |
| Motion | standard 300ms, reducedMotion 0ms | gpui animation, init_reduce_motion |

## 4. Component

| Component | Tái sử dụng Zed | Phát triển riêng Orbit |
| :--- | :--- | :--- |
| Button/Input/Select/Badge/Switch | crates/ui/, crates/component/ | — |
| DataTable, Modal focus trap | crates/ui/, crates/command_palette/ | — |
| ActivityTimeline | crates/agent_ui/ | — |
| TaskBoard (Kanban + List) | — | NEW |
| ModelTable / ModelDetail | — | NEW |
| OrbCompanion | — | NEW |
| WorkspaceModePicker | — | NEW |
| ProviderManager / SkillManager | — | NEW |

## 5. Tương tác & Accessibility

- Focus ring #EDEDED khi điều hướng bàn phím.
- F6 / Shift+F6 luân chuyển vùng.
- Phím mũi tên trong tree/table/palette/timeline.
- Alt+Up/Down reorder task (Orbit domain).
- Arrow trên separator resize panel (Zed ResizeHandle).
- Modal trap focus & khôi phục focus (command_palette).
- Không chỉ màu (kèm text/icon).

## 6. Ràng buộc

- Không giả định GPUI hỗ trợ CSS hoặc toàn bộ hiệu ứng prototype HTML.
- Motion standard 300ms, press feedback 80ms, reduced motion static/0ms.
- Không continuous redraw hoặc polling chỉ để tạo animation.
- Orbit Companion local, event-driven, không gọi LLM.

## 7. Unverified assumptions

- GPUI widget API chi tiết chưa verify bằng compile.
- Custom component (TaskBoard, ModelTable, OrbCompanion) chưa thiết kế chi tiết.
