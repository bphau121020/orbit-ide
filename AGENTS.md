# AGENTS.md — Orbit IDE

## Vai trò

Bạn là **Implementation Engineer** của dự án **Orbit IDE**. Bạn nhận task từ Project Architect thông qua Product Owner.

## Tổng quan dự án

Orbit IDE là IDE cá nhân, local-first, hướng đến sử dụng Rust và kế thừa những khả năng phù hợp của Zed. Sản phẩm không nhằm mục đích thương mại hoặc phát hành công khai.

## Quy tắc bắt buộc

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
12. Mọi task phải có báo cáo Markdown trong `docs/reports/`.
13. Chỉ tuyên bố hoàn thành khi đã xác minh kết quả.
14. UI/UX phải được duyệt trước khi triển khai sản phẩm chính thức.

## Phân quyền Skill và MCP

Chỉ kích hoạt công cụ liên quan đến task. Không tự ý cài đặt công cụ còn thiếu.

- **Superpowers**: workflow phát triển.
- **Karpathy Skills**: chất lượng và độ đơn giản của code.
- **UI UX Pro Max**: UX và Design System.
- **Taste Skill**: Art Direction và thẩm mỹ.
- **Anthropic Skills**: xử lý tài liệu chuyên biệt.
- **Context7**: tra cứu documentation.
- **Playwright**: kiểm thử tương tác, ưu tiên text và accessibility snapshot.
- **Chrome DevTools**: phân tích lỗi và hiệu năng khi cần thiết.

## Tài liệu dự án liên quan

- Tổng quan & mục tiêu: `docs/PROJECT.md`
- Quy tắc dự án: `docs/RULES.md`
- Lộ trình: `docs/ROADMAP.md`
- Trạng thái hiện tại: `docs/STATUS.md`
- Nhật ký quyết định: `docs/DECISIONS.md`
- Báo cáo task: `docs/reports/`

## Quy trình kết thúc task

1. Xác minh đầy đủ các tiêu chí nghiệm thu của task bằng công cụ phù hợp (CLI, filesystem, automated test).
2. Ghi báo cáo Markdown vào `docs/reports/<TASK-ID>.md`.

## Quy trình phát triển (SOURCE_FIRST_BUILD_LATER)

- Máy công ty chỉ dùng cho: architecture research, technical specification, Rust source implementation, Cargo manifest preparation, static source review, upstream API verification, dependency analysis, test case implementation, mock fixtures, documentation.
- Không cài system dependencies (MSVC, Windows SDK, CMake, Rust toolchain mới), không thay đổi PATH/registry, không chạy full native build, không chạy browser automation.
- Build, cargo check, native execution, runtime tests, benchmarking chuyển sang máy cá nhân tại nhà (DEFERRED_HOME).
- Thiếu native build toolchain không tự động chặn source implementation.
- Không đánh dấu kiểm thử chưa chạy là PASS.
- ARCH-002 đã hoàn thành architecture specification (Option A: Fork Zed v1.31.0 + Orbit crates), trạng thái `PARTIAL`, chờ Product Owner review trước CORE-001.
- CORE-001 đã hoàn thành source implementation (M0: local fork + orbit_core), trạng thái `PARTIAL`, chờ build verification tại máy nhà (DEFERRED_HOME).
- CORE-001-FIX đã hoàn thành source implementation (foundation integration & safety: APP_NAME="Orbit", bin="orbit", policy getters), trạng thái `PARTIAL`, chờ build verification tại máy nhà (DEFERRED_HOME).

3. Cập nhật `docs/STATUS.md` và dừng lại. Không tự động bắt đầu task tiếp theo.

## INCREMENTAL_VERIFIED_DEVELOPMENT

Với task recovery/restoration, áp dụng thêm các gate sau:

- Kiểm tra prerequisite source, repository identity và current inventory trước mỗi task.
- Nếu foundation source thiếu hoặc provenance không đủ, dừng và báo `BLOCKED`.
- Không tạo replacement workspace hoặc placeholder implementation khi chưa có source hợp lệ và được phê duyệt.
- Không đánh dấu full integration `PASS` từ standalone Cargo metadata/check/test.
- Backup/hash source hiện có trước mọi restoration action và bảo toàn uncommitted changes.

## REBUILD_FOUNDATION

- Option B chỉ được dùng khi Product Owner xác nhận; REBUILD-001 dùng official Zed `v1.31.0` tại revision `d62d34e7670e83f6972ce583a54530bab66e8d9e`.
- Clone/fetch vào staging riêng, validate provenance và metadata trước khi swap vào `native/`.
- Giữ upstream source/assets/license/toolchain; chỉ sửa manifest integration và `orbit_agent` trong phạm vi được phê duyệt.
- Không tạo `orbit_core`, `orbit_models`, `orbit_tasks` hoặc placeholder để che missing dependency.
- Full application build/runtime không được suy ra từ targeted recovery PASS.
- Historical CORE/AI/TASK reports không được coi là current source evidence sau rebuild; dùng `SOURCE_INVENTORY.md` và actual filesystem làm authority.
