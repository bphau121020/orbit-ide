# AGENTS.md — Orbit IDE

## CURRENT DIRECTIVE — CORE-002-NATIVE

`HOME_MODE` now prioritizes product implementation over Windows resource optimization. Apply `PRODUCT_FIRST_DEVELOPMENT`, `WINDOWS_UNTOUCHED`, `TOKEN_EFFICIENT_DEVELOPMENT`, `INCREMENTAL_VERIFIED_DEVELOPMENT`, `REUSE_FIRST` and `ZERO_COST_LOCK`.

- Do not modify Windows pagefile, registry, services, RAM, security or other operating-system configuration.
- Do not repeat resource/pagefile audits for unrelated implementation; optimize Orbit itself.
- Defer production release compilation until an appropriate product milestone; use targeted check, tests, fmt and Clippy during development.
- Preserve build caches, verification debt, Startup Safety and existing uncommitted changes. Do not turn temporary host limits into blockers for unrelated product implementation.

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
12. Task thông thường cập nhật `docs/STATUS.md` và `docs/CHANGELOG.md`; chỉ tạo report riêng cho major milestone, critical failure, security audit hoặc khi Product Owner yêu cầu.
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
- Current state: `docs/STATUS.md`
- Tóm tắt hoàn thành: `docs/CHANGELOG.md`
- Báo cáo chuyên sâu đang hoạt động: `docs/reports/`
- Historical reports: `docs/archive/reports/`

## Quy trình kết thúc task

1. Xác minh đầy đủ các tiêu chí nghiệm thu của task bằng công cụ phù hợp (CLI, filesystem, automated test).
2. Cập nhật `docs/STATUS.md`; ghi tóm tắt vào `docs/CHANGELOG.md` hoặc report riêng nếu task thuộc nhóm cần report.

## TOKEN_EFFICIENT_DEVELOPMENT

- Mặc định chỉ đọc `AGENTS.md`, `docs/STATUS.md`, prompt hiện tại và source liên quan trực tiếp.
- Ưu tiên metadata, targeted search, symbol lookup và line range; không recursive scan hoặc dump file/log lớn nếu không cần.
- Không tạo task spec, implementation plan hoặc report riêng cho task đơn giản nếu không có yêu cầu rõ ràng.
- Giữ nguyên test coverage và verification quality; tối ưu token không được làm giảm bằng chứng nghiệm thu.
- Không lặp lại requirements hoặc mô tả lại source hiển nhiên trong báo cáo.
- Với historical documents, chỉ inspect metadata và file liên quan; đề xuất archive mapping trước, không tự di chuyển/xóa.
- Không đọc toàn bộ `docs/` hoặc recursive search `docs/archive/` mặc định; chỉ mở archive khi cần historical evidence.

## Quy trình phát triển (SOURCE_FIRST_BUILD_LATER)

- Máy công ty chỉ dùng cho: architecture research, technical specification, Rust source implementation, Cargo manifest preparation, static source review, upstream API verification, dependency analysis, test case implementation, mock fixtures, documentation.
- Không cài system dependencies (MSVC, Windows SDK, CMake, Rust toolchain mới), không thay đổi PATH/registry, không chạy full native build, không chạy browser automation.
- Build, cargo check, native execution, runtime tests, benchmarking chuyển sang máy cá nhân tại nhà (DEFERRED_HOME).
- Thiếu native build toolchain không tự động chặn source implementation.
- Không đánh dấu kiểm thử chưa chạy là PASS.
- ARCH-002 đã hoàn thành architecture specification (Option A: Fork Zed v1.31.0 + Orbit crates), trạng thái `PARTIAL`, chờ Product Owner review trước CORE-001.
- CORE-001 đã hoàn thành source implementation (M0: local fork + orbit_core), trạng thái `PARTIAL`, chờ build verification tại máy nhà (DEFERRED_HOME).
- CORE-001-FIX đã hoàn thành source implementation (foundation integration & safety: APP_NAME="Orbit", bin="orbit", policy getters), trạng thái `PARTIAL`, chờ build verification tại máy nhà (DEFERRED_HOME).

## OFFICE_MODE / HOME_MODE

- `OFFICE_MODE` là mặc định trên máy công ty: không Administrator/UAC, không cài đặt, không privilege escalation, không sửa registry/system PATH/security configuration và không truy cập tài nguyên ngoài workspace.
- OFFICE_MODE chỉ cho phép read-only audit, metadata/source inspection, static review, documentation và test không cần native build.
- Không chạy native build, cargo check/test cần compilation, native runtime hoặc browser automation trong OFFICE_MODE. Chỉ dùng Playwright cho local web prototype khi task yêu cầu trực tiếp.
- OFFICE_MODE không gọi Rustup/Cargo/Rust commands có thể tự động sync channel, download component/target, cài toolchain hoặc thay đổi toolchain state; chỉ dùng Rust commands khi đã chứng minh read-only và không có auto-install side effect.
- `HOME_MODE` chỉ được áp dụng khi Product Owner xác nhận đúng môi trường; khi đó mới xử lý native prerequisites, Cargo/native build, runtime và deferred verification.
- Trong `OFFICE_MODE`, ưu tiên offline source editing và static analysis; chỉ sử dụng tools/skills/MCP hiện có và được phép.
- Không dùng VPN, proxy, tunnel, FakeIP hoặc sửa hosts/DNS; không thay đổi firewall, network configuration, security settings hoặc telemetry configuration.
- Không network/port scanning, external API/provider calls, automated web research, Git clone/fetch/pull/push hoặc download tools, dependencies, browser binaries.
- Không Rustup synchronization hoặc package-manager network operations; không tìm cách né monitoring, vượt security controls hoặc truy cập unrelated corporate resources.
- Localhost server và Playwright local testing chỉ thực hiện khi Product Owner xác nhận chính sách công ty cho phép.
- Owner đã cấp phép kiểm thử prototype UI cục bộ trong OFFICE_MODE cho UI-011-FIX và các lần xác minh tiếp theo: được tái sử dụng URL VS Code Live Server hiện hữu trên `localhost` hoặc `127.0.0.1`, không khởi tạo server mới và không bind ra LAN/public interface.
- Playwright MCP được phép cho kiểm thử local UI: DOM inspection, accessibility snapshot, console inspection, screenshot khi cần và responsive testing; chỉ dùng browser/tool đã cài sẵn.
- Phạm vi cho phép chỉ là local prototype testing; không external request, network/port scanning, download, installation, VPN, proxy, DNS, hosts hoặc security configuration change. Rustup/Cargo/native build vẫn `DEFERRED_HOME`.
- Nếu tool có khả năng phát sinh external network traffic ngoài phạm vi được phép, không gọi tool đó.
- Nếu task yêu cầu network access hoặc elevated privileges, báo `DEFERRED_HOME` và dừng phần công việc đó.
- Không tự động restore/reconstruct source thiếu ở bất kỳ mode nào; recovery phải có provenance và phê duyệt riêng.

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

## CURRENT SESSION — HOME_MODE

- Product Owner đã xác nhận máy hiện tại là personal development machine và kích hoạt `HOME_MODE` cho task `HOME-MODE-001`.
- Trong session này được phép dùng Rustup, Cargo, MSVC/Windows SDK, compiler, native verification và dependency download khi cần; không commit, push, deploy hoặc phá hủy dữ liệu.
- OFFICE_MODE rules ở trên vẫn được giữ nguyên để áp dụng cho các session tại máy công ty trong tương lai.
- HOME-MODE-001 không chạy full native application build hoặc launch upstream Zed; không suy ra startup/runtime PASS từ targeted domain verification.
- Mọi toolchain install phải giữ pinned Rust 1.100.0, không đổi global default không cần thiết; ưu tiên D: cho build artifacts khi phù hợp.
