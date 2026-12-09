# Orbit IDE — Native Implementation Handoff

Tài liệu này mô tả hợp đồng UI/UX và trạng thái để chuyển giao sang giai đoạn nghiên cứu kiến trúc Rust/Zed (`ARCH-001` trở đi). **Không giả định HTML/CSS ánh xạ trực tiếp sang GPUI** và **không chốt kiến trúc module Rust trước khi nghiên cứu source Zed**.

## 1. Application Shell Hierarchy & Layout Constraints

| Vùng | Vai trò | Kích thước (px) | Hành vi Resize / Collapse |
| :--- | :--- | :--- | :--- |
| `TitleBar` | Workspace title, Palette trigger, Layout toggles | Height `38` (fixed) | Fixed |
| `ActivityBar` | Global navigation (6 top + 3 bottom) | Width `44` (fixed) | Fixed |
| `Sidebar` | Contextual Explorer / Search | Default `240`, Min `180`, Max `420` | Resize (chuột + phím), double-click reset, `Ctrl+B` collapse/restore |
| `MainStage` | Multi-tab Editor hoặc Full View (9 views) | `flex: 1`, Min width `260` | Tự co giãn; đóng/mở/chuyển tab |
| `BottomPanel` | Terminal / Problems / Git Status | Default `200`, Min `120`, Max `480` | Resize (chuột + phím), double-click reset, `` Ctrl+` `` collapse/restore |
| `AgentPanel` | Multi-session Agent Timeline & Composer (radius `10px`) | Default `360`, Min `280`, Max `640` | Resize (chuột + phím), double-click reset, `Ctrl+Shift+A` collapse/restore |
| `StatusBar` | Branch, Zero Cost Lock, Active Task, Model, Telemetry | Height `26` (fixed) | Click segment mở view tương ứng |
| `CommandPalette` | Global modal overlay (radius `12px`) | Width `620`, top offset `68` | `Ctrl+K` / `Ctrl+Shift+P`, `Esc` đóng & khôi phục focus |

## 2. Design Token & Component Mapping Contract

- Native theme engine phải đọc hoặc ánh xạ trực tiếp từ `docs/design/DESIGN_TOKENS.json` v1.2.0 (`Monolith Refined — Soft Precision`):
  - Surfaces: `canvas #141416`, `surface #19191C`, `elevated #1F1F22`, `interactive #27272B`.
  - Borders: `default #303035`, `interactive #737373`, `focus #E4E4E7`.
  - Text: `primary #E4E4E7`, `secondary #A1A1AA`, `muted #92929C`, `disabled #5C5C66`.
  - Status: `success #4ADE80`, `warning #FBBF24`, `error #F87171`, `info #60A5FA`.
  - Typography: UI `"Inter Variable", Inter, "Segoe UI Variable", "Segoe UI", system-ui` (`20/14/12/13/12.5/11.5px`), Mono `"JetBrains Mono", "Cascadia Code", Consolas` (`13.5px` editor, `12.5px` terminal, `12px` telemetry `tabular-nums`) với `fontScale` (`0.9–1.5`).
  - Radius: `4/6/8/10/12px` (editor shell phẳng `0px`).
  - Motion: `80–180ms` (`press 80ms`, `hover 100ms`, `tab 120ms`, `dropdown 140ms`, `tooltip 150ms`, `palette 160ms`, `modal 180ms`), bắt buộc đưa về `0ms` khi `reducedMotion` bật hoặc OS `prefers-reduced-motion`.
  - Text overflow contract: single-line ellipsis + tooltip cho file/tab/model; `overflow-wrap` cho URL/path/error; không truncate thông điệp lỗi quan trọng.
- Shared UI Components cần triển khai ở tầng UI toolkit đích: `Button (Primary/Secondary/Ghost/Danger)`, `Input`, `Select`, `Badge (với dot/icon + text)`, `Switch`, `DataTable (tabular-nums)`, `SimpleBar/Sparkline (tĩnh)`, `Modal (focus trap)`, `ActivityTimeline`, `TaskBoard (Kanban + List)`.
- Toàn bộ component bắt buộc cài đủ 4 trạng thái bất đồng bộ/biên: `Loading`, `Empty`, `Error`, `Disabled`.

## 3. Keyboard Interactions & Accessibility Contract

- Focus ring (`#EDEDED`) hiển thị rõ khi điều hướng bằng bàn phím.
- Không truyền tải trạng thái chỉ bằng màu sắc (luôn kèm text label hoặc icon).
- `F6` / `Shift+F6` luân chuyển các vùng chính; phím mũi tên trong tree/table/palette/timeline; `Alt+Up/Down` reorder task trong `Queued`; `Arrow` trên `separator` resize panel.
- Modal (`CommandPalette`, `Create/Edit Task`, `Approval`) phải trap focus và trả focus về phần tử kích hoạt khi đóng.

## 4. State Ownership, Sync & Event Contracts

| Domain State | Nguồn sự thật (Production đích) | Đồng bộ liên view | Persistence |
| :--- | :--- | :--- | :--- |
| Layout & UI Prefs | UI Shell State | Title bar, Panels, Settings | Local workspace/app config |
| Active Model & Policy | AI Gateway / Router State | Model Intelligence, Agent Panel, Status Bar | Local config |
| Provider Health & Quota | Provider Manager Runtime | Providers, Model Availability, Observatory, Status Bar | Local config (KHÔNG lưu plain-text API key vào JSON thường; dùng OS credential store) |
| Task Queue & Dependencies | Local Task Engine (SQLite/JSON) | Task Workspace, Agent Workspace, Status Bar | Persistent queue state |
| Agent Sessions & Checkpoints | Agent Runtime | Agent Panel, Timeline, Observatory | Local checkpoint log |

**Event Contracts cốt lõi**:
- `ProviderStatusChanged(providerId, enabled, status)` -> tính lại `model.effectiveAvailability` và fallback `activeModel` nếu model hiện tại mất khả dụng.
- `ZeroCostLockToggled(enabled)` -> chặn model `freeEligible == false` khỏi Auto-select và Manual-select.
- `TaskStateChanged(taskId, newState)` -> kiểm tra cycle (DFS), cập nhật `Blocked`/`Queued` của task phụ thuộc và kích hoạt task tiếp theo nếu `sequentialQueue == true`.
- `RateLimited(modelId)` -> tạo checkpoint -> `RouteSwitched(from, to)` -> ghi `FailoverEvent` vào Observatory.

## 5. Phân tách Prototype vs Native Implementation

| Nhóm | Nội dung |
| :--- | :--- |
| **UI behavior giữ nguyên** | Bố cục 7 vùng, 10 màn hình, bảng màu Monolith v1.1.0, Activity Timeline collapsed mặc định, Trust tags (`Confirmed/Estimated/Unknown/Stale`), Sequential Queue (max 1 Running), Keyboard shortcuts & focus restoration. |
| **Prototype-only behavior** | Nút `Simulate Failover Scenario`, dropdown mô phỏng 12 trạng thái Agent, modal mở thư mục bằng nhập text, `Test Connection` kiểm tra chuỗi endpoint giả lập. |
| **Mock data thay bằng Real Backend** | File tree & code editor (thay bằng Zed buffer/FS), Terminal & Git status (thay bằng PTY/libgit2 hoặc git CLI), Provider API & Quota headers, Coding benchmark feed, Credential storage (thay bằng Windows Credential Manager / keyring). |
| **Chờ nghiên cứu Zed/GPUI (`ARCH-001`)** | Cách tích hợp hoặc tham khảo Zed workspace/editor/GPUI; cấu trúc pane/dock trong GPUI; cơ chế lưu trữ local state (SQLite vs JSON); kiến trúc process/async runtime cho AI Gateway & MCP client. |
## UI-005 v1.3.0 Implementation Notes

- Native shell nên sở hữu workspace layout store theo `project_id + workspace_mode`; không đóng session chỉ vì panel bị collapse.
- Notification Center cần một event bus dùng chung cho task completion, failover, provider error, quota reset, settings saved, test result và approval required.
- Orb chỉ là consumer của event bus, không gọi model/API; renderer cần dừng animation khi window hidden hoặc reduced motion.
- Model detail và task overflow phải giữ keyboard path tương đương click path.
- Prototype dùng `localStorage` để mô phỏng; native implementation không được coi đây là storage contract cuối cùng.

## UI-005-FIX Notes

- Native localization nên giữ `language` ở user/workspace preferences và cập nhật label qua resource table, không dịch technical identifiers.
- Notification scheduler phải lưu deadline còn lại khi pause bởi hover/focus và hủy timer khi dismiss/unmount.
- Agent composer draft cần thuộc session/workspace state để không mất khi layout rerender hoặc chuyển mode.
