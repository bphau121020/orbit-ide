# Orbit IDE — Design System (Monolith Fluid Experience v1.3.0)

Nguồn giá trị token chính thức nằm tại `docs/design/DESIGN_TOKENS.json` (`v1.3.0`).

## 1. Surface Hierarchy (4 tầng phẳng Soft Precision)

Phân biệt tầng bằng độ sáng nền tông zinc dịu mắt và đường viền `1px solid #303035`, hạn chế đóng khung card lồng nhau:

| Tầng | Token | Giá trị | Vai trò áp dụng |
| :--- | :--- | :--- | :--- |
| Level 0 | `color.background.canvas` | `#141416` | Nền gốc cửa sổ, vùng Editor code, nền Terminal, vùng collapse nội bộ. |
| Level 1 | `color.background.surface` | `#19191C` | Title bar, Activity bar, Sidebar, AI Panel, Status bar, bảng và card phẳng. |
| Level 2 | `color.background.elevated` | `#1F1F22` | Agent composer, Task card, Toolbar button, Modal/Command Palette, hover row. |
| Level 3 | `color.background.interactive` | `#27272B` | Active tab, selected row/item, hover control, segmented active. |

## 2. Typography & Font Scaling

- **UI Stack**: `"Inter Variable", Inter, "Segoe UI Variable", "Segoe UI", system-ui, sans-serif` (chỉ dùng font local, không request ngoài; fallback tự nhiên trên Windows: `Segoe UI`).
- **Code Stack**: `"JetBrains Mono", "Cascadia Code", Consolas, monospace` (fallback thực tế đã xác minh trên Windows: `Cascadia Code`, `Consolas`).
- **Scale chính thức**:
  - Page title `20px/28px (600)`, Section title `14px/20px (500)`, Panel title `12px/18px (500)`.
  - UI body `13px/19px (400)`, Button `12.5px/18px (500)`, Input `13px/20px (400)`, Metadata `11.5px/17px (400)`.
  - Agent response `13px/21px (400)`, Code editor `13.5px/22px`, Terminal `12.5px/20px`, Telemetry `12px/18px (tabular-nums)`.
- **Quy tắc**: Hạn chế uppercase toàn bộ; không lạm dụng weight 600/700; hỗ trợ `--font-scale` (`0.9 / 1.0 / 1.1 / 1.25 / 1.5`).

## 3. Geometry, Spacing, Overflow & Motion

- **Radius**: `4px` (badge/small), `6px` (button/tab/tree item), `8px` (input/select/task card), `10px` (card/composer/table container), `12px` (modal/Command Palette). Không bo góc lớn cho editor shell.
- **Spacing**: `2, 4, 6, 8, 10, 12, 16, 20, 24, 32px`.
- **Chrome heights**: Title bar `38px`, Activity bar `44px`, Tab bar `36px`, Status bar `26px`, File tree row `28px`, Compact button `28px`, Standard button `32px`, Input `34px`, Table row `34–38px`.
- **Overflow & Wrapping**: Bắt buộc `min-width: 0` / `minmax(0, 1fr)` trên flex/grid container động; file/tab/model dùng single-line ellipsis + `title` tooltip; URL/path dùng `overflow-wrap: anywhere`; không truncate thông điệp lỗi quan trọng.
- **Motion**: Transition tương tác chuẩn `300ms`, press feedback `80ms`, easing `cubic-bezier(0.2, 0.8, 0.2, 1)`. Cấm `transition: all`, không animate resize/layout nặng, tự chuyển `0ms` khi `prefers-reduced-motion: reduce` hoặc bật cài đặt Reduced Motion.

## 5. Monolith Fluid Experience v1.3.0

- Layout được lưu theo workspace/project với bốn mode `Coding`, `Agent`, `Management`, `Focus`; Agent Panel có thể pin và trạng thái agent vẫn được báo trên Status Bar khi panel ẩn.
- Activity Bar có tooltip, accessible name, active indicator và chế độ expanded có text label.
- Model Intelligence mặc định `Compact`, hỗ trợ `Detailed` và mở detail bằng click/keyboard; dữ liệu mock luôn được gắn ngữ cảnh Demo/Mock.
- Notification Center dùng shared toast layer tối đa ba toast, history, DND, deduplication, live region và không tự lấy keyboard focus.
- Orb là SVG local static fallback; state mapping đến shared application events, tôn trọng reduced motion, document visibility và không dùng API/LLM.

## 4. Contrast & Accessibility Audit (WCAG 2.1 — v1.2.0)

Đo thực tế trên 4 bề mặt (`#141416` / `#19191C` / `#1F1F22` / `#27272B`):

| Token | Giá trị | Contrast Ratio (Canvas / Surface / Elevated / Interactive) | Đánh giá WCAG 2.1 |
| :--- | :--- | :--- | :--- |
| `Text Primary` | `#E4E4E7` | `14.50 / 13.82 / 12.96 / 11.73` | Đạt AAA (>= 7:1) |
| `Text Secondary` | `#A1A1AA` | `7.18 / 6.84 / 6.41 / 5.81` | Đạt AA (>= 4.5:1) |
| `Text Muted` | `#92929C` | `5.97 / 5.69 / 5.33 / 4.83` | Đạt AA (>= 4.5:1) |
| `Text Disabled` | `#5C5C66` | `2.78 / 2.65 / 2.49 / 2.25` | Miễn trừ WCAG 1.4.3 (disabled) |
| `Success` | `#4ADE80` | `10.56 / 10.07 / 9.43 / 8.54` | Đạt AA/AAA |
| `Warning` | `#FBBF24` | `11.02 / 10.51 / 9.85 / 8.91` | Đạt AA/AAA |
| `Error` | `#F87171` | `6.65 / 6.34 / 5.94 / 5.38` | Đạt AA |
| `Info` | `#60A5FA` | `7.24 / 6.90 / 6.47 / 5.85` | Đạt AA |
| `Border Default` | `#303035` | `1.40 / 1.34 / 1.25 / 1.13` | Vách ngăn bố cục tĩnh |
| `Border Interactive` | `#737373` | `3.88 / 3.70 / 3.47 / 3.14` | Đạt WCAG 1.4.11 (>= 3:1) |
| `Border Focus` | `#E4E4E7` | `14.50 / 13.82 / 12.96 / 11.73` | Đạt WCAG 1.4.11 & 2.4.7 |
