# Orbit IDE — Nhật ký quyết định (Decisions)

## Các quyết định đã xác nhận (từ đặc tả dự án)

| ID | Hạng mục | Nội dung quyết định | Nguồn |
| :--- | :--- | :--- | :--- |
| DEC-001 | Định vị sản phẩm | Orbit IDE là IDE cá nhân, local-first, không thương mại và không phát hành công khai. | Đặc tả INIT-001 |
| DEC-002 | Định hướng công nghệ nền tảng | Hướng đến sử dụng Rust và kế thừa những khả năng phù hợp của Zed. | Đặc tả INIT-001 |
| DEC-003 | Trình tự ưu tiên | Design-first: **UI/UX Design** là giai đoạn đầu tiên và phải được duyệt trước khi triển khai sản phẩm chính thức. | Đặc tả INIT-001 |
| DEC-004 | Workspace | Sử dụng trực tiếp workspace hiện tại `d:\projects\orbit_ide`, không tạo thư mục lồng nhau. | Đặc tả INIT-001 |
| DEC-005 | Art Direction & Design System | Áp dụng chính thức Art Direction **Monolith — Pure Utility** cùng bộ Design Tokens v1 (đơn sắc `#090909`–`#292929`, trạng thái `Success/Warning/Error/Info`, font `Inter`/`JetBrains Mono`). | Product Owner / UI-001 |
| DEC-006 | Accessibility Tokens Update | Cập nhật `text.muted` thành `#8A8A8A`, giữ `border.default: #292929`, bổ sung `border.interactive: #737373` và `border.focus: #EDEDED`, hỗ trợ font scaling và reduced motion. | Product Owner / UI-002 |
| DEC-007 | Stack kỹ thuật UI Prototype | Interactive UI Prototype (`UI-002`) sử dụng HTML5, CSS thuần, Vanilla JavaScript, Local SVG và LocalStorage (không framework, không npm, không CDN). Không áp đặt lên kiến trúc sản phẩm chính thức. | Đặc tả UI-002 |
| DEC-008 | Design Freeze Gate | Hoàn tất Design & Edge Case Audit (`UI-003`), đặt trạng thái đóng băng thiết kế tại `AWAITING_OWNER_APPROVAL` cho đến khi Product Owner phê duyệt trực tiếp. | Kiểm toán UI-003 |
| DEC-009 | Visual Refinement (v1.2.0) | Nâng cấp Art Direction từ *Monolith — Pure Utility* thành **Monolith Refined — Soft Precision**: nền zinc `#141416`–`#27272B`, border `#303035`/`#737373`/`#E4E4E7`, text `#E4E4E7`/`#A1A1AA`/`#92929C`/`#5C5C66`, radius `4–12px`, typography mềm mại ít uppercase và transition `80–180ms`. | Product Owner / UI-004 |

## Các hạng mục chưa quyết định (Deferred)

Các hạng mục dưới đây cố ý **chưa được quyết định** để giữ đúng phạm vi từng task:

- **Kiến trúc source code & Zed/GPUI Integration (`ARCH-001`)**: Cách kế thừa/tích hợp Zed source, ánh xạ GPUI component/dock/theme, cấu trúc async runtime cho AI Gateway & MCP, lưu trữ local state (SQLite/JSON) và Windows Credential Manager cho API keys.
## UI-005 — Monolith Fluid Experience

- Chọn enhancement layer Vanilla JS để mở rộng prototype mà không thay đổi sequential queue, failover, routing hoặc thêm dependency.
- Chọn SVG local cho Orb để giữ runtime offline, không phát sinh license/network và dễ có static fallback.
- Chọn Notification Center lưu history trong state prototype; toast không tự focus và DND chỉ ẩn presentation, không mất event.
