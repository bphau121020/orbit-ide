# Orbit IDE — Information Architecture

## 1. Bản đồ 10 màn hình & Vị trí trong Shell

Tất cả màn hình dùng chung khung cửa sổ Desktop (`Title Bar 36px` + `Activity Bar 44px` + `Status Bar 24px`), trừ `Welcome & Projects` (hiển thị khi chưa mở workspace) và `Command Palette` (overlay modal toàn cục).

| # | Màn hình / View | Loại hiển thị | Điểm truy cập chính |
| :--- | :--- | :--- | :--- |
| 1 | **Welcome & Projects** | Full Workspace View (khi chưa mở repo) hoặc Tab/Modal mở dự án | Khởi động app, `Ctrl+O` / `Title Bar > Project Switcher` |
| 2 | **Main Editor** | Khung làm việc mặc định (Sidebar + Multi-tab Editor + Bottom Terminal + AI Panel) | Activity Bar `Explorer` (`Ctrl+Shift+E`), mở file |
| 3 | **Agent Workspace** | Right Resizable Panel (`360px` mặc định) hoặc Full Focus Tab | Activity Bar `Agent` / `Ctrl+Shift+A` |
| 4 | **Model Intelligence** | Main View hoặc Drawer/Tab từ Status Bar & Agent Header | Activity Bar `Models` (`Ctrl+Shift+M`), Status bar model badge |
| 5 | **AI Observatory** | Main View (bảng & biểu đồ telemetry tĩnh) | Activity Bar `Observatory` (`Ctrl+Shift+Y`) |
| 6 | **Task Workspace** | Main View (Kanban + List View) | Activity Bar `Tasks` (`Ctrl+Shift+K`) |
| 7 | **Provider Manager** | Main View (cấu hình API endpoint, key local, health check) | Activity Bar `Providers` hoặc link từ Model Intelligence |
| 8 | **Skills & MCP** | Main View (danh sách Skills cục bộ & MCP servers) | Activity Bar `Skills & MCP` |
| 9 | **Settings** | Main View (2 cột: Category tree + Key/Value settings) | Activity Bar đáy `Settings` (`Ctrl+,`) |
| 10 | **Command Palette** | Centered Overlay Modal (`width: 600px`, top offset `72px`) | `Ctrl+K` / `Ctrl+Shift+P` từ mọi màn hình |

## 2. Global Navigation vs Contextual Navigation

- **Global Navigation**:
  - `Title Bar (36px)`: Tên workspace hiện tại + Project switcher trigger, Quick command trigger (`Ctrl+K`), Layout toggles (Sidebar, Bottom Panel, AI Panel), Window controls (Minimize/Maximize/Close cho Windows).
  - `Activity Bar (44px)`: 6 biểu tượng chính phía trên (`Explorer`, `Search`, `Agent`, `Tasks`, `Models`, `Observatory`) + 3 biểu tượng cấu hình phía dưới (`Providers`, `Skills & MCP`, `Settings`). Hiển thị vạch `2px #EDEDED` bên trái item active.
  - `Command Palette`: Truy cập tức thời 10 màn hình, chuyển model, bật/tắt panel, chạy task action qua prefix: `>` (commands), `@` (files/symbols), `#` (tasks/models).
  - `Status Bar (24px)`: Trái: Workspace/Git branch + Zero Cost Lock badge + Active Task pill; Phải: Active Model + Routing mode + Live tok/s + Quota summary + Panel health. Click vào pill mở nhanh view tương ứng.
- **Contextual Navigation**:
  - **Sidebar**: Chuyển ngữ cảnh theo chế độ Explorer / Search / Outline (hoặc đóng hoàn toàn khi mở các view toàn vùng như Observatory, Settings).
  - **Editor Tab Bar (34px)**: Danh sách file/view đang mở, hỗ trợ split pane trái/phải, close, dirty indicator (`#EDEDED` dot).
  - **AI Panel Header**: Multi-tab Agent Workspace (mỗi tab là 1 agent session độc lập), nút `+ New Session`, nút đổi Model/Mode (`Auto / Fast / Max Coding / Eco`), nút Expand/Collapse panel.
  - **Task Workspace Header**: Toggle `Kanban | List`, bộ lọc state/priority, nút `+ New Task`, nút `Pause Queue / Resume Queue`.

## 3. Panel Hierarchy & Resize / Collapse / Restore Rules

```text
+-------------------------------------------------------------------------+
| Title Bar (36px, fixed)                                                 |
+----+--------------+----------------------------------+------------------+
| A  | Sidebar      | Multi-tab Editor / Main View     | Agent Panel      |
| c  | (240px def)  | (flex: 1, min 320px)             | (360px def)      |
| t  | [180..420px] |                                  | [280..640px]     |
| i  |              +----------------------------------+                  |
| v  |              | Bottom Terminal (200px def)      |                  |
| i  |              | [120..480px]                     |                  |
+----+--------------+----------------------------------+------------------+
| Status Bar (24px, fixed)                                                |
+-------------------------------------------------------------------------+
```

| Panel | Mặc định | Min / Max | Collapse & Restore |
| :--- | :--- | :--- | :--- |
| Sidebar | `240px` (Open) | `180px` / `420px` | `Ctrl+B` hoặc Title Bar icon; ghi nhớ chiều rộng trước khi collapse để restore đúng kích thước. |
| AI / Agent Panel | `360px` (Open) | `280px` / `640px` | `Ctrl+Shift+A` hoặc icon header; có thể mở rộng thành tab chính trong Editor area. |
| Bottom Terminal | `200px` (Collapsed hoặc Open tùy workspace state) | `120px` / `480px` | `` Ctrl+` `` hoặc click Status bar terminal toggle; restore lại chiều cao đã lưu. |
| Main Editor / View | `flex: 1` | Min `320px` width | Không thể collapse; tự co giãn khi resize các panel xung quanh. |

- **Double-click Resize Handle (`4px` hit-area trên viền `1px`)**: Reset panel về kích thước mặc định (`240px` / `360px` / `200px`).
- **Persistence**: Lưu trạng thái `open/collapsed`, kích thước từng panel và danh sách tab đang mở theo từng workspace cục bộ.

## 4. Keyboard Navigation Map

| Phím tắt | Phạm vi | Hành động |
| :--- | :--- | :--- |
| `Ctrl+K` / `Ctrl+Shift+P` | Toàn cục | Mở / đóng Command Palette |
| `F6` / `Shift+F6` | Toàn cục | Chuyển focus tuần tự qua các vùng chính (Activity Bar -> Sidebar -> Editor -> Terminal -> AI Panel -> Status Bar) |
| `Ctrl+B` | Toàn cục | Collapse / Restore Sidebar |
| `Ctrl+Shift+A` | Toàn cục | Focus hoặc Collapse / Restore Agent Panel |
| `` Ctrl+` `` | Toàn cục | Collapse / Restore Bottom Terminal |
| `Ctrl+1..6` | Toàn cục | Chuyển nhanh View trên Activity Bar |
| `Ctrl+Tab` / `Ctrl+W` | Tab Bar / Agent Tabs | Chuyển tab / Đóng tab đang focus |
| `Up / Down / Left / Right` | Tree, Table, List, Kanban | Di chuyển focus giữa item/cell/column |
| `Enter` / `Space` | Controls / Timeline step | Kích hoạt action hoặc mở rộng/thu gọn chi tiết step |
| `Esc` | Modal / Popover / Palette | Đóng lớp trên cùng và trả focus về nguồn |
