# Orbit IDE — Interactive Prototype Guide (`UI-002`)

## 1. Cách chạy trên Windows

### Cách 1: Static Local Server (Khuyến nghị)

Chạy lệnh sau tại thư mục gốc dự án (`d:\projects\orbit_ide`):

```powershell
python -m http.server 4173 --bind 127.0.0.1 --directory prototype
```

Mở trình duyệt tại:

```text
http://127.0.0.1:4173/
```

Để dừng server: nhấn `Ctrl+C` trong cửa sổ terminal đang chạy lệnh.

### Cách 2: Mở trực tiếp bằng trình duyệt

Do toàn bộ mã nguồn dùng HTML5, CSS thuần, classic scripts (`defer`) và Local SVG inline (không dùng ES Module `import/export` hay `fetch` tài nguyên ngoài), có thể mở trực tiếp tệp `prototype/index.html` trên trình duyệt.

## 2. Cấu trúc thư mục `prototype/`

| Đường dẫn | Vai trò |
| :--- | :--- |
| `prototype/index.html` | Điểm vào HTML5 và thứ tự nạp styles/scripts |
| `prototype/styles/tokens.css` | CSS Custom Properties đồng bộ với `DESIGN_TOKENS.json` v1.1.0 |
| `prototype/styles/base.css` | Reset, typography, buttons, inputs, badges, switches, tables, modals |
| `prototype/styles/shell.css` | Bố cục 7 vùng, resize handles, collapse/restore, status bar |
| `prototype/styles/views.css` | Bố cục chuyên biệt cho 10 màn hình |
| `prototype/assets/icons.js` | Bộ SVG icon cục bộ (`16x16`), không emoji, không CDN |
| `prototype/js/mock-data.js` | Dữ liệu mô phỏng (projects, files, 6 providers, models, tasks, sessions, observatory, skills/MCP) |
| `prototype/js/state.js` | Shared State Store, LocalStorage persistence (`orbit_ide_proto_v1`), Auto-select, Sequential Queue, Mock Failover |
| `prototype/js/components.js` | Helper render an toàn (`esc`), badge, switch, mock syntax highlight, modal focus trap |
| `prototype/js/views-core.js` | View 1 (Welcome), View 2 (Main Editor), View 3 (Agent Workspace) |
| `prototype/js/views-ai.js` | View 4 (Model Intelligence), View 5 (AI Observatory) |
| `prototype/js/views-ops.js` | View 6 (Task Workspace), View 7 (Provider Manager), View 8 (Skills & MCP), View 9 (Settings) |
| `prototype/js/shell.js` | Shell chrome & View 10 (Command Palette) |
| `prototype/js/app.js` | Event delegation, resize bằng chuột/bàn phím, global shortcuts, focus stability |

## 3. Lưu ý dữ liệu & bảo mật

- Toàn bộ trạng thái được lưu cục bộ qua `localStorage` dưới khóa `orbit_ide_proto_v1`.
- Không lưu API key thật vào `localStorage`; trường Credential trong Provider Manager chỉ giữ chuỗi mask (`••••xxxx`).
- Để đặt lại toàn bộ dữ liệu mô phỏng, mở **Settings > Reset Prototype Data**.
