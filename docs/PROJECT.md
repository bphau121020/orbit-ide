# Orbit IDE — Tổng quan dự án

## Định vị

**Orbit IDE** là IDE cá nhân, ưu tiên xử lý trên máy, phát triển bằng Rust trên nền Zed và GPUI. Mã nguồn Orbit được công khai theo [GPL-3.0-or-later](../LICENSE). Các thành phần có giấy phép riêng giữ nguyên điều khoản của chúng. Dự án đang phát triển và chưa phát hành bản cài đặt chính thức. Xem [hướng dẫn đóng góp](../CONTRIBUTING.md).

## Mục tiêu và ưu tiên cốt lõi

- Nhẹ, nhanh, mượt, tối ưu tài nguyên.
- UI/UX tối giản, tinh tế, design-first.
- Unified AI Gateway hỗ trợ nhiều provider.
- Free model discovery và coding benchmark ranking.
- Smart model routing, quota monitoring, token/s monitoring.
- Automatic failover và task checkpoint.
- Multi-tab Agent Workspace.
- Task Queue, Kanban và Todo.
- Token optimization, Skills và MCP.
- Agent tập trung thực thi, hạn chế diễn giải.

## Nguyên tắc triển khai

- Tiếp cận theo hướng **design-first**: UI/UX Design là giai đoạn đầu tiên và phải được duyệt trước khi triển khai sản phẩm chính thức.
- Tuân thủ chặt chẽ phạm vi từng task; không tự ý quyết định trước Art Direction, framework UI prototype hoặc kiến trúc source code khi chưa tới task chuyên trách.
- Mọi thay đổi và kết quả nghiệm thu đều phải được ghi nhận rõ ràng trong tài liệu dự án (`docs/`).

## Cấu trúc tài liệu

- `AGENTS.md`: Hướng dẫn vận hành và quy tắc bắt buộc cho Implementation Engineer.
- `docs/PROJECT.md`: Mục tiêu, định vị và ưu tiên của dự án.
- `docs/RULES.md`: Bộ quy tắc bắt buộc và phân quyền công cụ.
- `docs/ROADMAP.md`: Lộ trình các giai đoạn phát triển của dự án.
- `docs/STATUS.md`: Trạng thái task hiện tại và task tiếp theo.
- `docs/DECISIONS.md`: Các quyết định kỹ thuật, thiết kế và những hạng mục chờ quyết định.
- `docs/design/`: Tài liệu thiết kế UI/UX.
- `docs/architecture/`: Tài liệu kiến trúc hệ thống.
- `docs/tasks/`: Đặc tả task đang active.
- `docs/reports/`: Báo cáo active hoặc blocker hiện tại.
- `docs/archive/tasks/`, `docs/archive/reports/`, `docs/archive/plans/`: Historical evidence, không đọc mặc định.
