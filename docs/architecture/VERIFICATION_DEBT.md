# VERIFICATION_DEBT — ARCH-001

Danh sách kiểm thử prototype HTML chưa hoàn thành (từ UI-005-QA.md, BLOCKED) cần chuyển sang native. Ánh xạ mỗi khoản nợ sang subsystem native tương ứng. Không đánh dấu PASS cho test chưa chạy.

Nguồn: `docs/reports/UI-005-QA.md` (trình tự chưa xác minh do thiếu browser runtime automation).

| STT | Kiểm thử prototype chưa hoàn thành | Mức xác minh prototype | Subsystem native tương ứng | Crate/module Orbit đề xuất | Phân loại xử lý | Ghi chú |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Keyboard navigation | Chưa chạy | Keymap / input | crates/keymap_editor/, crates/gpui/ | ADAPT | Zed đã có default-windows.json + keymap_editor |
| 2 | Focus trap & focus restoration | Chưa chạy | Modal / focus | crates/command_palette/, crates/gpui/ | KEEP / ADAPT | Zed command_palette modal trap focus |
| 3 | Accessible names | Chưa chạy | Accessibility / UI | crates/ui/, crates/gpui/ | ADAPT | GPUI accessibility tree cần mapping |
| 4 | Localization | Chưa chạy | Settings / i18n | crates/settings/, assets/ | ADAPT | FT-21 (UI-005-FIX), giữ technical identifiers |
| 5 | Font scaling | Chưa chạy | Theme / text | crates/theme/, crates/gpui/, DESIGN_TOKENS.json | ADAPT | fontScale 0.9–1.5 |
| 6 | Text overflow | Chưa chạy | UI components | crates/ui/, crates/gpui/ | ADAPT | single-line ellipsis + tooltip |
| 7 | Notification lifecycle | Chưa chạy | Notifications | crates/notifications/ | KEEP / ADAPT | toast 5s, error persistent, DND |
| 8 | Orb lifecycle | Chưa chạy | Agent UI / Orb | crates/agent_ui/ (OrbCompanion) | NEW | Orb không gọi API, dừng animation khi hidden |
| 9 | Reduced Motion | Chưa chạy | GPUI animation / settings | crates/gpui/, crates/zed/src/zed.rs (`init_reduce_motion`) | ADAPT | 0ms khi OS prefers-reduced-motion |
| 10 | Workspace persistence | Chưa chạy | Workspace / DB / settings | crates/workspace/, crates/db/, crates/settings/ | KEEP / ADAPT | project_id + workspace_mode |
| 11 | Agent draft persistence | Chưa chạy | Agent / settings / DB | crates/agent/, crates/agent_settings/, crates/db/ | EXTEND | draft thuộc session/workspace state |
| 12 | Runtime regression | Chưa chạy | Toàn bộ native shell | Tất cả crate trên | — | Chạy sau khi có native build |
| 13 | Idle performance | Chưa chạy | Telemetry / profiler (tắt) | crates/telemetry/ (DISABLE), crates/miniprofiler_ui/ | ADAPT | Đo idle RAM/CPU, không gửi cloud |

## 2. Trạng thái nợ

- UI-005 và UI-005-FIX giữ nguyên lịch sử `PARTIAL`.
- UI-005-QA giữ nguyên `BLOCKED` (không được sửa prototype).
- Mọi khoản nợ trên được chuyển sang native với trạng thái `NOT_STARTED` cho đến khi có native build và chạy kiểm thử.

## 3. Cách chuyển sang native

- Mỗi khoản nợ trên được chuyển thành task kiểm thử native trong giai đoạn sau (không phải ARCH-001).
- Không đánh dấu `PASS` cho bất kỳ khoản nào cho đến khi có bằng chứng chạy trên native build Orbit.

## 4. Ghi chú ARCH-002

- ARCH-002 đã mapping các nợ verification này vào specification native (orbit_ui, orbit_store, orbit_agent, orbit_tasks).
- Toàn bộ khoản nợ giữ trạng thái `NOT_STARTED` cho đến khi CORE-001 build thành công tại nhà và chạy kiểm thử.

