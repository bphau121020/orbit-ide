# Orbit IDE — Design Brief (v1.2.0)

## 1. Bối cảnh & Định hướng

**Orbit IDE** là IDE cá nhân, local-first, hướng đến Rust và kế thừa những khả năng phù hợp của Zed. Giai đoạn thiết kế đi trước triển khai kỹ thuật (**design-first**). Art Direction được nâng cấp từ *Monolith — Pure Utility* lên **Monolith Refined — Soft Precision** (`UI-004`) nhằm đạt độ mềm mại, thoáng mắt và chính xác cao khi làm việc nhiều giờ liên tục.

Tham chiếu nguyên tắc: **Linear** (typography, spacing, hierarchy), **Raycast** (control & popup polish), **Zed** (native editor layout), **Vercel** (monochrome visual consistency). Không sao chép nguyên bản bất kỳ sản phẩm nào.

## 2. Đối tượng & Ngữ cảnh sử dụng

- **Người dùng**: Lập trình viên cá nhân làm việc chuyên sâu với code và AI agent cục bộ.
- **Nền tảng mục tiêu**: Desktop Windows (ưu tiên hàng đầu; không thiết kế mobile layout).
- **Phương thức thao tác**: Keyboard-first, hỗ trợ chuột chính xác cho kéo-thả/resize panel.

## 3. Design Principles

| Nguyên tắc | Ý nghĩa thực thi |
| :--- | :--- |
| **Code First** | Vùng soạn thảo code chiếm diện tích ưu tiên và không bị che khuất bởi AI chrome. |
| **Quiet Interface** | Nền tối đơn sắc, đường viền mảnh `1px`, loại bỏ mọi chi tiết trang trí gây nhiễu thị giác. |
| **Information Density** | Tối ưu mật độ thông tin hữu ích trên một màn hình desktop; dùng font compact và bảng dữ liệu chuẩn. |
| **Functional Beauty** | Thẩm mỹ đến từ lưới căn chỉnh, tỷ lệ hình học nhất quán và phân cấp chữ rõ ràng. |
| **Performance First** | Không hiệu ứng nặng; chuyển trạng thái tức thì hoặc trong `80–150ms`, tôn trọng `prefers-reduced-motion`. |
| **Invisible AI** | AI agent hoạt động như công cụ thực thi có cấu trúc (activity timeline), thu gọn suy luận và log mặc định. |
| **Keyboard-first** | Mọi màn hình, panel, palette và tác vụ chính đều điều khiển trọn vẹn qua bàn phím. |
| **Desktop-first** | Thiết kế cho cửa sổ desktop nhiều vùng đồng thời (multi-pane), có resize/collapse/restore. |
| **Local-first** | Minh bạch dữ liệu cục bộ, trạng thái thật (`confirmed` / `estimated` / `unknown` / `stale`), không giả lập quota. |

## 4. Visual Direction — Monolith Refined

- **Được phép**: Đơn sắc tông zinc dịu mắt (`#141416` đến `#303035`), bề mặt phẳng, đường viền mảnh `1px`, bo góc có phân cấp (`4/6/8/10/12px`, giữ phẳng cho editor shell), typography mềm mại ít uppercase, khoảng thở tinh tế và màu trạng thái (`Success`, `Warning`, `Error`, `Info`) chỉ dùng kèm icon/nhãn.
- **Cấm tuyệt đối**: Gradient, glassmorphism/blur, glow/drop-shadow lớn, hiệu ứng 3D, animation lặp liên tục, emoji làm icon, hình ảnh trang trí, hoặc biến IDE thành SaaS dashboard.

## 5. Phạm vi tài liệu UI-001

Bao gồm hệ thống Design Tokens, Design System, Information Architecture (10 màn hình), UX Flows, Component Specs và Screen Specs đủ chi tiết để triển khai prototype ở `UI-002` mà không tự suy đoán thiết kế. Không quyết định framework prototype hay kiến trúc source code trong tài liệu này.
