# Orbit IDE — Component Specifications

Mọi component dùng `border: 1px solid #303035` (`border.default`) cho phân tách bố cục, `#737373` (`border.interactive`) cho viền control tương tác, `#E4E4E7` (`border.focus`) cho focus ring, bo góc theo thang `4/6/8/10/12px`, không gradient/glow/shadow, icon Local SVG `16px`.

## 1. Shell & Layout Components

| Component | Kích thước & Token (v1.2.0) | States & Interaction | Keyboard & ARIA |
| :--- | :--- | :--- | :--- |
| `TitleBar` | `height: 38px`, bg `#19191C`, border-b `#303035` | Nút layout toggle (Sidebar, Bottom, AI Panel) đổi trạng thái active `#27272B`; workspace label `.truncate` + tooltip. | `role="banner"`, nút toggle có `aria-pressed`. |
| `ActivityBar` | `width: 44px`, bg `#19191C`, border-r `#303035` | Icon `16px` trong nút `34x34px` radius `6px`; active có bar trái `2px #E4E4E7` + bg `#27272B`. | `role="navigation"`, `aria-current="page"`. |
| `TabBar` | `height: 36px`, bg `#19191C`, border-b `#303035` | Tab pill radius `6px`, `max-width: 210px`, tên file `.truncate` + `title`, nút close không bị cắt; transition `120ms`. | `role="tablist"`, `Left/Right`, `Ctrl+W`. |
| `StatusBar` | `height: 26px`, bg `#19191C`, border-t `#303035`, `11.5px` | Segment pill radius `4px` hover `#27272B`, `max-width` + `.truncate` chống tràn, telemetry `tabular-nums`. | `role="contentinfo"`, từng pill có `title`/`aria-label`. |
| `ResizeHandle` | Hit area `5px`, đường chỉ `1px` hiện khi hover/drag (`#737373`) | Không animate layout khi kéo; double-click reset kích thước mặc định. | `role="separator"`, `aria-orientation`, phím mũi tên chỉnh bước `16px`. |
| `CollapsiblePanel` | Sidebar (`240px`), AI Panel (`360px`), Terminal (`200px`) | Thu gọn về `display: none` giữ state; restore bằng shortcut hoặc Title bar toggle. | `aria-expanded`, giữ focus hợp lý. |

## 2. Core UI Primitives

| Component | Anatomy & Variants (v1.2.0) | States (`Hover / Press / Focus / Disabled / Error`) |
| :--- | :--- | :--- |
| `Button` | `Primary` (bg `#E4E4E7`, text `#141416`), `Secondary` (bg `#1F1F22`, border `#303035`), `Ghost`, `Danger`. Compact `28px`, Standard `32px`, radius `6px`, `12.5px` weight `500`. | Hover `100ms` (`#27272B` / `opacity: 0.9`); Press `80ms`; Focus `2px solid #E4E4E7`; Disabled text `#5C5C66`. |
| `Input / Search` | Bg `#141416`, border `1px #737373`, text `#E4E4E7`, placeholder `#92929C`, radius `8px`, height `34px`. | Hover border `#A1A1AA`; Focus border `#E4E4E7`; Error border `#F87171`; Disabled bg `#19191C`, text `#5C5C66`. |
| `Select / Dropdown` | Height `34px` (hoặc `28px` `.select-compact`), radius `8px`/`6px`, transition `140ms`. | Hover/Focus đồng bộ Input; option đầy đủ không tràn khỏi container. |
| `Badge / StatusTag` | Min-height `21px`, padding `2px 7px`, radius `4px`, `11.5px`. | Dot `6px` hoặc icon + nhãn chữ trên nền `#1F1F22`, border `#303035`, `white-space: nowrap`. |
| `Toggle / Switch` | Track `34x19px`, radius `10px`, OFF bg `#27272B` border `#737373`, ON bg `#E4E4E7` hoặc `#4ADE80`. | Focus ring `#E4E4E7`; Disabled opacity `0.45`; `role="switch"`, `aria-checked`. |
| `DataTable` | Header bg `#19191C` (`11.5px` `#A1A1AA`), row `36px`, border-b `#303035`, wrapper radius `10px` có `overflow-x: auto`. | Hover `#1F1F22`, Selected `#27272B`; số dùng `12px tabular-nums`; tích hợp empty state. |
| `SimpleBar / Sparkline` | Bar `6px` radius `3px` trên track `#27272B`; SVG sparkline dùng `var(--border-default)` và `var(--text-primary)`. | Tĩnh, không animation nền, cập nhật tức thì kèm số liệu. |
| `Modal / ConfirmDialog` | Bg `#1F1F22`, border `#303035`, radius `12px`, enter `180ms` (`160ms` cho Command Palette), backdrop tối không blur. | Focus trap, `Esc` và nút `X` (`.closest`) đóng sạch, gỡ listener và trả focus về opener. |

## 3. Domain Components

### 3.1 `ActivityTimeline` & `TimelineStepItem` (Agent Workspace)
- **Structure**: Dọc thoáng bằng khoảng thở `12px`, bỏ khung hộp border kín lồng nhau; mỗi step dùng vạch trái `2px` theo trạng thái (`#60A5FA`, `#FBBF24`, `#F87171`, `#4ADE80`).
- **Prompt Composer**: Khối riêng bo tròn `10px` trên nền `#1F1F22`, border `#303035` chuyển `#737373` khi focus-within, textarea thoáng không border con, thanh action tích hợp ở đáy composer.
- **Collapsed by Default**: Dòng header hiển thị `[Icon trạng thái] [Tên bước] [Target file/tool] [Duration]`. Hai khối **Reasoning** và **Tool Output** mặc định thu gọn (`[> Reasoning (collapsed)]`, `[> Tool Output: 42 lines]`).
- **Expanded State**: Mở panel con nền `#090909`, font `JetBrains Mono 13px` / `11px`, có nút `Copy` và `Open in Editor`.
- **Approval Gate**: Khi ở trạng thái `Waiting approval`, hiển thị khối nổi bật viền `1px #FBBF24` với tóm tắt hành động sắp thực hiện và 2 nút `Approve (Ctrl+Enter)` / `Reject (Esc)`.
- **Session Footer Summary**: Luôn neo gọn dưới timeline với 5 chỉ số: `Files changed`, `Token usage (In/Out)`, `Duration`, `Test results`, `Blocker`.

### 3.2 `ModelPicker` & `ModelRow` (Model Intelligence)
- **Mode Bar**: Segmented control 4 chế độ (`Auto` | `Fast` | `Max Coding` | `Eco`), active nền `#202020`, text `#EDEDED`.
- **Trust Badges**: Phân biệt rõ nguồn dữ liệu cạnh giá trị: `[C] Confirmed` (`#4ADE80`), `[E] Estimated` (`#60A5FA`), `[U] Unknown` (`#A1A1A1`, hiển thị `—`), `[S] Stale` (`#FBBF24`, kèm tooltip/text thời điểm cập nhật).
- **Row Fields**: Tên model, Provider, Coding benchmark (+ nguồn & ngày cập nhật), tok/s, TTFT, Quota remaining (ẩn số giả nếu unknown), Reset time, Context window, Tool calling (`Yes/No`), Availability (`Ready/Degraded/Unavailable`), Free eligibility (`Free/Paid/Credits`), Auto-select indicator.
- **Disabled / Unavailable Row**: Text `#525252`, hiện lý do (ví dụ `Zero Cost Lock enabled` hoặc `Quota exhausted until 00:00 UTC`), không cho chọn làm primary.

### 3.3 `TaskBoard` & `TaskCard` (Task Workspace)
- **View Switcher**: `Kanban` (7 cột theo 7 states) và `List View` (DataTable dày đặc thông tin).
- **TaskCard Fields**: Task ID (`TASK-042`), Title (tối đa 2 dòng), Priority badge (`P0..P3`), Dependency indicator (`Blocked by TASK-040`), Active Model/Session link, Action controls (`Pause`, `Resume`, `Retry`, `Cancel`, `Move Up/Down`).
- **Sequential Execution Indicator**: Task đang `Running` có viền trái `2px #60A5FA`; chỉ 1 task `Running` tại 1 thời điểm. Khi `Blocked`, hiện rõ ID dependency chưa xong.

### 3.4 `CommandPaletteModal`
- **Structure**: Input tìm kiếm trên cùng (`autofocus`, placeholder `Type a command, > action, @ file, # task/model...`), danh sách kết quả cuộn dọc max 10 dòng hiển thị cùng lúc, footer hướng dẫn phím (`↑↓ Navigate  ↵ Select  Esc Close`).
- **States**: `Empty` ("No matching commands"), `Loading` (khi index workspace lần đầu), `Disabled` item (hiện lý do bên phải như `No active workspace`).
## 4. v1.3.0 Shared Components

| Component | Behavior | Accessibility |
| :--- | :--- | :--- |
| `WorkspaceModePicker` | Coding, Agent, Management, Focus; layout lưu theo project và mode. | Native select có accessible label. |
| `NotificationCenter` | History, deduplication, DND, tối đa 3 toast; Success/Info auto-dismiss 5s. | Live region, close/action, không tự focus. |
| `ModelDetail` | Click/Enter mở provider, score, source, trust, availability và lý do block. | Row keyboard reachable. |
| `TaskOverflowMenu` | Primary action trên card; Cancel/Edit trong overflow. | Có keyboard alternative. |
| `OrbCompanion` | SVG local, một instance, state mapping, static fallback khi reduced motion/hidden. | `aria-label` mô tả state. |
