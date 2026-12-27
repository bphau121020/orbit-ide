# Orbit IDE — Nhật ký quyết định (Decisions)

## DEC-018 — Công khai mã nguồn Orbit, 2026-12-27

Chủ dự án duyệt đưa nguyên văn [GPL v3](../native/LICENSE-GPL) vào [LICENSE](../LICENSE) ở thư mục gốc. Mã Orbit dùng `GPL-3.0-or-later` theo các manifest hiện có. GPUI và các thành phần có giấy phép riêng giữ nguyên điều khoản và thông tin bản quyền. Quyết định này cập nhật phạm vi mã nguồn đã nêu tại DEC-001, DEC-010, DEC-011 và DEC-013. Các mốc trước đó được giữ làm lịch sử. Việc phát hành binary vẫn chờ nghiệm thu riêng.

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

## Các quyết định đã xác nhận (từ ARCH-001)

| ID | Hạng mục | Nội dung quyết định | Nguồn |
| :--- | :--- | :--- | :--- |
| DEC-010 | Kiến trúc (chốt cuối) | Phương án A: Fork Zed v1.31.0 + Orbit crates, Rust + GPUI, Windows desktop, single-user, local-first, personal use only. | Product Owner / ARCH-002 |
| DEC-011 | License boundary | Chưa chốt: 210 crate core GPL-3.0-or-later, 37 crate Apache-2.0 (bao gồm gpui). Cần quyết định phân phối/local-first trước khi viết code native. | ARCH-001 |
| DEC-012 | Quy trình phát triển | Áp dụng `SOURCE_FIRST_BUILD_LATER`: máy công ty chỉ research/specification/source implementation/static review; build và runtime verification chuyển sang máy cá nhân (DEFERRED_HOME). Không cài system dependencies trên máy công ty. | ARCH-001 follow-up |
| DEC-013 | Sử dụng & phân phối | `PERSONAL_USE_ONLY`, `DISTRIBUTION: NONE`. Không xây dựng hệ thống thương mại, cloud service, collaboration hoặc distribution pipeline. | Product Owner / ARCH-002 |
| DEC-014 | Zed revision | Fork từ Zed v1.31.0 (commit d62d34e7670e83f6972ce583a54530bab66e8d9e), shallow clone tại `d:\HAUBP\research\zed-v1.31.0`. | ARCH-001 / ARCH-002 |
| DEC-015 | Local fork & orbit_core | Tạo local workspace tại `d:\\projects\\orbit_ide\\native`, copy tracked files từ upstream, thêm crate `orbit_core` (identity, version, upstream revision, local-first policy, Zero Cost Lock default). Không sửa upstream research directory. | CORE-001 |

| DEC-016 | Foundation reconstruction | Product Owner chọn Option B: rebuild từ official Zed tag `v1.31.0`, revision `d62d34e7670e83f6972ce583a54530bab66e8d9e`; không coi historical reports là source evidence và không tái tạo crate thiếu từ report. | Product Owner / REBUILD-001 |
| DEC-017 | Recovery integration boundary | Giữ `orbit_agent` hiện có, đăng ký member tối thiểu vào reconstructed upstream workspace, chưa tạo `orbit_core`, `orbit_models` hoặc `orbit_tasks`; shared identity/routing/task integration chuyển REBUILD-002/003/004. | REBUILD-001 |


## UI-005 — Monolith Fluid Experience

- Chọn enhancement layer Vanilla JS để mở rộng prototype mà không thay đổi sequential queue, failover, routing hoặc thêm dependency.
- Chọn SVG local cho Orb để giữ runtime offline, không phát sinh license/network và dễ có static fallback.
- Chọn Notification Center lưu history trong state prototype; toast không tự focus và DND chỉ ẩn presentation, không mất event.
