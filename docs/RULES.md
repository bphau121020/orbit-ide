# Orbit IDE — Quy tắc dự án

Tài liệu này quy định các nguyên tắc bắt buộc áp dụng xuyên suốt quá trình phát triển Orbit IDE.

## 1. Quy tắc bắt buộc

1. Luôn giao tiếp và báo cáo bằng tiếng Việt.
2. Không tự ý thêm comment vào source code.
3. Chỉ thực hiện đúng phạm vi task.
4. Ưu tiên giải pháp đơn giản, dễ bảo trì.
5. Không tự ý commit, push hoặc deploy.
6. Không tự ý xóa hoặc ghi đè dữ liệu hiện có.
7. Không sử dụng screenshot, hình ảnh hoặc browser capture nếu không được yêu cầu.
8. Ưu tiên CLI, text output và automated testing.
9. Không gửi lại toàn bộ file hoặc log dài nếu không cần thiết.
10. Không tự ý sử dụng API trả phí.
11. Không tiết lộ API key, secret hoặc credential.
12. Task thông thường cập nhật `docs/STATUS.md` và `docs/CHANGELOG.md`; report riêng chỉ dành cho major milestone, critical failure, security audit hoặc yêu cầu của Product Owner.
13. Chỉ tuyên bố hoàn thành khi đã xác minh kết quả.
14. UI/UX phải được duyệt trước khi triển khai sản phẩm chính thức.

## 2. Phân quyền Skill và MCP

Chỉ kích hoạt công cụ liên quan trực tiếp đến phạm vi task hiện tại. Không tự ý cài đặt công cụ còn thiếu.

| Công cụ | Loại | Phạm vi sử dụng |
| :--- | :--- | :--- |
| Superpowers | Skill | Workflow phát triển |
| Karpathy Skills | Skill | Chất lượng và độ đơn giản của code |
| UI UX Pro Max | Skill | UX và Design System |
| Taste Skill | Skill | Art Direction và thẩm mỹ |
| Anthropic Skills | Skill | Xử lý tài liệu chuyên biệt |
| Context7 | MCP | Tra cứu documentation |
| Playwright | MCP | Kiểm thử tương tác, ưu tiên text và accessibility snapshot |
| Chrome DevTools | MCP | Phân tích lỗi và hiệu năng khi cần thiết |

## 3. Quy tắc kiểm soát phạm vi

- Không tự ý đưa ra quyết định về Art Direction, framework UI prototype hoặc kiến trúc source code ngoài phạm vi task được giao.
- Không tự động chuyển sang thực thi task kế tiếp sau khi hoàn thành task hiện tại.
