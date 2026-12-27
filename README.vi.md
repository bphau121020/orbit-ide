# Orbit IDE

**Môi trường lập trình ưu tiên xử lý trên máy, giúp bạn kiểm soát thay đổi do AI tạo ra, chi phí dùng model và cách tiếp tục công việc sau gián đoạn.**

[English](README.md) · [Build trên Windows](CONTRIBUTING.md#build-on-windows) · [Kết quả CI](https://github.com/bphau121020/orbit-ide/actions/workflows/core.yml) · [Báo lỗi](https://github.com/bphau121020/orbit-ide/issues/new/choose) · [Bảo mật](SECURITY.md)

Editor và CLI dùng chung bộ xử lý tác vụ và nhật ký SQLite. Ví dụ, nếu Orbit đóng sau khi một công cụ đã bắt đầu sửa tệp nhưng chưa ghi nhận kết quả, lần mở tiếp theo sẽ giữ trạng thái chưa rõ kết quả. Orbit yêu cầu đối chiếu trước khi thử lại để tránh thực hiện cùng thao tác hai lần.

> **Bản phát triển cho Windows x64.** Hiện cần build từ mã nguồn. Giao diện vẫn chờ nghiệm thu và kết nối suy luận với nhà cung cấp thật chưa được xác minh. Chưa có gói phát hành chính thức.

## Thử phần lõi mà không cần API key

Chuẩn bị Git, PowerShell 7, [Rust theo phiên bản của dự án](native/rust-toolchain.toml), rustfmt và Clippy. Trên Windows, dùng cửa sổ lệnh dành cho nhà phát triển Visual Studio x64 có sẵn trình liên kết MSVC.

```powershell
git clone https://github.com/bphau121020/orbit-ide.git
Set-Location orbit-ide
pwsh -NoProfile -File ./scripts/check-core.ps1
```

Tìm dòng `zero_cost_lock_blocks_paid_unknown_and_potential_overage ... ok`. [Bài kiểm thử](native/crates/orbit_models/tests/model_tests.rs) đưa ra ba model, lần lượt có phí, chưa rõ giá và có nguy cơ tính phí vượt hạn mức. Kết quả mong đợi là loại cả ba và chờ người dùng quyết định.

[Lệnh kiểm tra](scripts/check-core.ps1) chạy rustfmt, Clippy và test cho ba crate về chính sách, chọn model và hàng đợi. Lần đầu Cargo có thể tải mã phụ thuộc. Khi cache đã đủ, thêm `-Offline`. Quy trình này không build cả IDE và không gọi dịch vụ AI.

## Các luồng có thể kiểm tra

| Luồng | Phạm vi hiện có |
| --- | --- |
| [Agent](native/crates/agent_ui/src/agent_panel.rs) và [CLI](native/crates/orbit_cli/) | Chế độ Ask, Plan, Agent và Queue, tham chiếu ngữ cảnh và model theo phiên |
| [Review](native/crates/agent_ui/src/agent_diff.rs) | Xem thay đổi theo tệp và từng đoạn, chấp nhận, từ chối, hoàn tác và xử lý xung đột với nội dung chưa lưu |
| [Chọn model](native/crates/orbit_models/) | Kiểm tra chi phí và quota. Lưu khóa hoặc tìm thấy model vẫn cần bước cấp quyền riêng trước khi gửi yêu cầu |
| [Control Center](native/crates/orbit_agent/src/control_center.rs) | Xem phiên và cấu hình provider qua địa chỉ loopback, đăng nhập bằng mã dùng một lần |
| [Khôi phục](native/crates/orbit_agent/tests/recovery_tests.rs) | Mỗi hồ sơ có một tiến trình quản lý tại một thời điểm. Nhật ký lưu tình trạng thao tác để đối chiếu khi khởi động lại |

Các bài kiểm thử Groq và OpenRouter dùng dữ liệu mô phỏng. MCP chỉ cho phép đường chạy `IsolatedLocal` trong bộ nhớ sau khi được duyệt. Các giới hạn này áp dụng trong ứng dụng và không thay thế sandbox của hệ điều hành.

## Tham gia dự án

Bạn có thể bắt đầu bằng việc tái hiện lỗi hủy tác vụ hoặc xung đột khi sửa tệp chưa lưu. Hãy dùng thư mục thử nghiệm và dữ liệu giả. Ghi rõ điều bạn mong đợi và điều thực tế xảy ra. [Hướng dẫn đóng góp](CONTRIBUTING.md) có lệnh build, cách thử CLI và quy trình gửi pull request. [Nhật ký thay đổi](docs/CHANGELOG.md) và [các mục chờ xác minh](docs/architecture/VERIFICATION_DEBT.md) ghi lại tiến độ.

Orbit phát triển độc lập trên nền [Zed v1.31.0](https://github.com/zed-industries/zed/tree/d62d34e7670e83f6972ce583a54530bab66e8d9e) và GPUI. [Bản đồ mã nguồn](README.md#where-to-start-in-the-source) phân biệt phần nền tảng và sáu crate Orbit.

Mã Orbit dùng [GPL-3.0-or-later](LICENSE). Các thành phần có giấy phép riêng giữ nguyên điều khoản và thông tin bản quyền, bao gồm [GPUI](native/crates/gpui/Cargo.toml) theo [Apache-2.0](native/LICENSE-APACHE).
