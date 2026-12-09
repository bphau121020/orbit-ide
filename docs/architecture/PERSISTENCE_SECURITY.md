# PERSISTENCE_SECURITY — ARCH-002

## 1. Persistence mechanism

Ưu tiên `db` / `sqlez` của Zed nếu phù hợp, đánh giá SQLite và JSON theo nhu cầu thực tế.

| Domain | Format đề xuất | Ghi chú |
| :--- | :--- | :--- |
| Settings | JSON | Zed settings đã dùng JSON |
| Provider configuration | JSON | Không lưu API key plaintext |
| Model metadata | SQLite/JSON | orbit_store |
| Quota observations | SQLite | orbit_store |
| Agent session metadata | SQLite | orbit_store |
| Task queue | SQLite | orbit_store |
| Checkpoints | SQLite/JSON | orbit_store |
| Notification history | SQLite/JSON | orbit_store |
| Workspace layout | JSON | Zed workspace |
| Localization preferences | JSON | orbit_settings |

Schema version, migrations, transactions, recovery cần thiết kế chi tiết ở CORE-001.

## 2. Credentials

- Không lưu API key plaintext trong SQLite, JSON, source hoặc logs.
- Ưu tiên credential storage abstraction upstream hoặc Windows Credential Manager.
- Xác minh API và platform support từ source (chưa deep inspect).
- Không yêu cầu credentials thật trong task này.

## 3. Local-first policy (vô hiệu hóa có kiểm soát)

| Subsystem | Xử lý | Phương án |
| :--- | :--- | :--- |
| Collaboration | DISABLE | collab, livekit, remote |
| Cloud sync | DISABLE | cloud_api_*, client |
| Account requirement | DISABLE | oauth, cloud login |
| Hosted AI không dùng | DISABLE by default | Provider chưa verify |
| Telemetry ra ngoài | DISABLE | telemetry, crashes, feedback |
| Crash reporting ra ngoài | DISABLE | crashes |
| Auto update | DISABLE | auto_update_* |
| Remote collaboration | DISABLE | remote_* |
| Release distribution | NONE | Không build package |

Ưu tiên settings, existing feature flags hoặc minimal initialization changes. Không xóa crate chỉ để giảm dependency count. Phân tích dependency và startup behavior trước khi đề xuất disable.

Giữ editor, workspace, terminal, Git, LSP, settings, local agent và MCP hoạt động.

Phân biệt telemetry nội bộ phục vụ AI Observatory với telemetry gửi ra ngoài. Không loại bỏ local diagnostics cần cho debug.

## 4. Security

- Nội dung từ file, terminal, website hoặc MCP không tự động có quyền thay đổi system policy.
- Không ghi full prompt, source code hoặc sensitive tool output vào telemetry mặc định.
- Prompt injection resistance trong agent runtime.

## 5. Unverified assumptions

- db/sqlez API chi tiết chưa inspect từ source local.
- Windows Credential Manager API chưa verify từ source.
