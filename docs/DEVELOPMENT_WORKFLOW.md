# Orbit IDE — Development Workflow

## Quy tắc cốt lõi: SOURCE_FIRST_BUILD_LATER

- Máy công ty chỉ dùng cho **architecture research**, **technical specification**, **Rust source implementation**, **Cargo manifest preparation**, **static source review**, **upstream API verification**, **dependency analysis**, **test case implementation**, **mock fixtures**, **documentation**.
- Không cài system dependencies, không cài MSVC/Windows SDK/CMake/Rust toolchain mới, không thay đổi PATH/registry, không chạy full native build, không chạy browser automation.
- Build, cargo check, native execution, runtime tests, benchmarking được chuyển sang máy cá nhân tại nhà (DEFERRED_HOME).

## Phạm vi được phép (máy công ty)

- Architecture research & technical specification (ARCH-002 đã hoàn thành, CORE-001 chờ review).
- Rust source implementation (không build quá nhiều subsystem phụ thuộc code chưa compile).
- Cargo manifest preparation.
- Static source review (dựa trên source Zed đã clone tại `d:\HAUBP\research\zed-v1.31.0`).
- Upstream API verification (không hallucinate API/crate name/dependency version).
- Dependency analysis.
- Test case implementation & mock fixtures.
- Documentation.
- Lightweight checks bằng công cụ sẵn có nếu được phép.

## Hoãn xác nhận (DEFERRED_HOME)

- Windows native toolchain installation.
- Cargo check/build.
- Native application execution.
- Unit/integration tests cần compilation.
- Native UI runtime tests.
- Accessibility runtime tests.
- Provider API integration tests.
- CPU/RAM/GPU benchmarking.

Không đánh dấu kiểm thử chưa chạy là PASS.

## Mức trạng thái task

| Hạng mục | Các giá trị |
| :--- | :--- |
| Implementation | COMPLETE / PARTIAL / NOT_STARTED |
| Static Review | PASS / FAIL / NOT_RUN |
| Compilation | PASS / FAIL / DEFERRED |
| Runtime Verification | PASS / FAIL / DEFERRED |
| Overall | VERIFIED / UNVERIFIED / PARTIAL / BLOCKED / FAIL |

Thiếu native build toolchain không tự động chặn source implementation. Phải dừng nếu task có vấn đề kiến trúc hoặc dependency chưa thể giải quyết bằng source inspection.

## TOKEN_EFFICIENT_DEVELOPMENT

- `docs/STATUS.md` là authority cho current state và giữ dưới khoảng 100 dòng.
- `docs/CHANGELOG.md` ghi tóm tắt completed tasks, khoảng 5–10 dòng mỗi task.
- Report riêng chỉ dành cho major milestone, critical failure, security audit hoặc yêu cầu trực tiếp của Product Owner.
- Không tạo task spec/plan riêng cho task đơn giản; không đọc toàn bộ historical docs mặc định.
- Ưu tiên metadata, targeted search, symbol lookup và line range; không dump full source, Cargo.lock hoặc compiler logs.
- Không giảm test coverage hoặc bỏ verification để tiết kiệm token.
- Historical task/report/plan không tự động bị xóa hoặc di chuyển; chỉ đề xuất archive mapping và giữ nguyên links/evidence cho tới khi được duyệt.

## Kiến trúc

- Design Freeze v1.3.0 vẫn `APPROVED`.
- Giữ nguyên lịch sử ARCH-001 `PARTIAL` và ARCH-002 `PARTIAL`.
- ENV-001 và ARCH-001-POC runtime verification chuyển sang `DEFERRED_HOME`.
- Product Owner đã chọn Option A (Fork Zed v1.31.0 + Orbit crates).
- Chưa tự bắt đầu CORE-001.

## Ràng buộc

- Không sửa prototype HTML.
- Không sửa upstream Zed source.
- Không triển khai feature trong task cập nhật workflow này.
- Không commit, push hoặc deploy.
- Không cần tạo report riêng cho task cập nhật workflow thông thường; ghi thay đổi vào CHANGELOG và STATUS.

## INCREMENTAL_VERIFIED_DEVELOPMENT

Áp dụng cho recovery, workspace integrity và foundation restoration:

- Kiểm tra prerequisite source, actual project root, Git identity và current inventory trước mỗi task.
- Backup và hash source hiện có trước restoration; giữ nguyên uncommitted changes.
- Nếu foundation source thiếu hoặc provenance chưa đủ, dừng ở `BLOCKED` và liệt kê source cần Product Owner cung cấp.
- Không replacement workspace, placeholder crate, reclone upstream, apply stash hoặc chọn version chỉ theo timestamp.
- Standalone Cargo metadata/check/test phải ghi rõ `STANDALONE_VERIFICATION_ONLY`; không suy ra full integration pass.
- Full workspace validation chỉ thực hiện sau khi source pinned, lockfile, toolchain, license và Orbit crates được xác minh.

## REBUILD_FOUNDATION

- Product Owner authorization là prerequisite cho Option B; upstream revision phải được xác minh qua official remote, tag và exact commit.
- Rebuild luôn dùng staging riêng, preservation backup/hash và safe swap; không clone đè `native/`.
- Cargo.lock upstream được hash trước integration; chỉ chấp nhận thay đổi do Cargo resolution cần thiết cho local member.
- Targeted check/test/fmt/clippy của `orbit_agent` là recovery verification; không đồng nghĩa native application build/runtime PASS.
- Sau task phải cập nhật source inventory, roadmap, status và dừng để Product Owner review.
