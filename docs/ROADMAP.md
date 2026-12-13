# Orbit IDE — Lộ trình phát triển (Roadmap)

Lộ trình của Orbit IDE tuân theo nguyên tắc **design-first**: giai đoạn thiết kế UI/UX được thực hiện đầu tiên và phải được duyệt trước khi triển khai sản phẩm chính thức.

## Giai đoạn 0 — Khởi tạo nền tảng (Initialization)

- **INIT-001**: Thiết lập cấu trúc tài liệu, quy tắc bắt buộc, định hướng dự án, lộ trình, trạng thái và báo cáo khởi tạo trong workspace Orbit IDE.

## Giai đoạn 1 — UI/UX Design (Giai đoạn đầu tiên)

> **Cổng kiểm soát bắt buộc**: UI/UX phải được duyệt trước khi triển khai sản phẩm chính thức.

Mục tiêu:
- Định hình **Art Direction & Design Brief** (`UI-001`).
- Xây dựng Design System tối giản, tinh tế, nhất quán với định hướng nhẹ, nhanh, mượt.
- Thiết kế trải nghiệm tổng thể cho IDE, Multi-tab Agent Workspace, Task Queue, Kanban và Todo.
- Thẩm định và phê duyệt phương án UI/UX trước khi bước vào triển khai kỹ thuật chính thức.

*Lưu ý: Art Direction cụ thể và framework UI prototype chưa được quyết định ở giai đoạn khởi tạo và sẽ được xác định trong các task thiết kế chuyên biệt.*

## Giai đoạn 2 — Kiến trúc & Nền tảng cốt lõi (Architecture & Core Foundation)

Mục tiêu định hướng (chưa chốt thiết kế kỹ thuật chi tiết):
- Xác định kiến trúc hệ thống phù hợp với định hướng local-first, Rust và kế thừa các khả năng phù hợp của Zed.
- Quy hoạch ranh giới module, tối ưu tài nguyên và cơ chế task checkpoint.

## Giai đoạn 3 — Unified AI Gateway & Model Intelligence

Mục tiêu định hướng:
- Unified AI Gateway hỗ trợ nhiều provider.
- Free model discovery và coding benchmark ranking.
- Smart model routing, quota monitoring, token/s monitoring.
- Automatic failover và token optimization.

## Giai đoạn 4 — Agent Workspace, Task Management & Tooling

Mục tiêu định hướng:
- Multi-tab Agent Workspace.
- IDE-CORE-001 capability gate: native shell/workspace/project restore → filesystem/save/buffer/tabs/splits → editor/input/search/keymap → terminal/Problems → Git → LSP → debugger/extensions/settings → Orbit context/permission bridge. Each gate requires HOME_MODE compile/runtime evidence; prototype and source presence do not close it.
- Task Queue, Kanban và Todo.
- Tích hợp Skills và MCP.
