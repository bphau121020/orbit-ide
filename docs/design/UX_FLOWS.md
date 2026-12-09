# Orbit IDE — UX Flows

## Flow 1: Khởi động & Mở Workspace

```text
[App Launch]
   |
   +--> (Có workspace gần nhất?) --Yes--> [Restore Main Editor + Layout State]
   |
   +--> No --> [1. Welcome & Projects]
                  |-- Chọn Recent Project --> [2. Main Editor]
                  |-- Open Local Folder  --> [OS Folder Picker] --> [2. Main Editor]
                  '-- Clone / New Empty  --> [2. Main Editor]
```

- Không hiển thị modal quảng cáo hoặc onboarding nhiều bước gây cản trở; người dùng vào thẳng danh sách project gần đây hoặc `Ctrl+O`.

## Flow 2: Thực thi Agent Task & Vòng đời 12 trạng thái

```text
[User nhập prompt trong Agent Tab]
   |
   v
(1. Planning) --> (2. Reading files) --> (3. Editing files) --> (4. Running tools) --> (5. Testing)
   |                    |                      |                        |                    |
   |                    |                      +--> [6. Waiting approval] <-- (Hành động rủi ro/ghi file ngoài phạm vi)
   |                    |                             |-- Approve --> Tiếp tục bước kế
   |                    |                             '-- Reject  --> [12. Paused] / [9. Restoring checkpoint]
   |                    |
   |                    +--> [7. Rate limited] --> [8. Switching provider] --> Quay lại bước dở từ checkpoint
   |
   +--> Kết thúc thành công: [10. Completed] (Hiển thị file changes, token usage, duration, test results)
   +--> Gặp lỗi không phục hồi: [11. Failed] (Hiển thị blocker + nút Retry / Restore Checkpoint)
   +--> Người dùng bấm Pause (`Esc` / Pause): [12. Paused] (Giữ checkpoint để Resume)
```

**Quy tắc hiển thị trong dòng thời gian**:
- Mỗi bước là một `TimelineStepItem` gọn 1 dòng tiêu đề + status badge + duration/token meta.
- **Tool output** và **Reasoning** mặc định ở trạng thái **Collapsed**. Chỉ mở khi người dùng nhấn `Enter`/`Click` hoặc khi bước đó chuyển sang `Failed` / `Waiting approval` cần kiểm tra nguyên nhân.
- Cuối phiên/step hoàn chỉnh luôn tóm tắt: số file đã sửa (`+lines / -lines`), tổng token input/output, thời gian thực thi, kết quả test (`Passed/Failed/Skipped`) và blocker (nếu có).

## Flow 3: Model Intelligence & Automatic Failover

```text
[Request gửi đi với Mode: Auto | Fast | Max Coding | Eco]
   |
   +--> Kiểm tra Zero Cost Lock:
   |       |-- ON  --> Chỉ lọc model có Free eligibility = Free/Confirmed
   |       '-- OFF --> Dùng tập model đã bật trong Provider Manager
   |
   +--> Chọn Model ứng viên theo Mode:
   |       |-- Auto       : Cân bằng Coding Benchmark + Availability + Quota remaining
   |       |-- Fast       : Ưu tiên TTFT thấp nhất & tok/s cao nhất
   |       |-- Max Coding : Ưu tiên Coding Benchmark cao nhất & Context window đủ lớn
   |       '-- Eco        : Ưu tiên Free / Chi phí thấp / Tiết kiệm quota
   |
   v
[Gửi Request] --(HTTP 429 / Timeout / Provider Error)--> [State: Rate limited]
   |                                                          |
   |                                                          v
   |                                              [State: Switching provider]
   |                                                - Ghi log vào Failover History (Observatory)
   |                                                - Bảo toàn context tại Task Checkpoint
   |                                                - Chọn model dự phòng cùng cấp (hoặc Free nếu Zero Cost Lock ON)
   |                                                          |
   +--(Có model dự phòng khả dụng) <--------------------------+
   |
   +--(Không còn model khả dụng) --> [State: Paused / Blocked] + Thông báo rõ lý do & Reset timer thực (không bịa quota)
```

**Quy tắc độ tin cậy dữ liệu Model**:
- Mọi chỉ số (Benchmark, tok/s, TTFT, Quota remaining, Reset time) phải gắn tag nguồn dữ liệu:
  - `Confirmed`: Dữ liệu đo/trả về trực tiếp từ provider header hoặc local benchmark run.
  - `Estimated`: Ước tính nội suy từ lịch sử phiên gần đây.
  - `Unknown`: Chưa có dữ liệu từ provider -> hiển thị `—` (`Unknown`), tuyệt đối không tự điền số giả.
  - `Stale`: Dữ liệu cũ quá ngưỡng thời gian -> cảnh báo màu `Warning (#FBBF24)` kèm timestamp cập nhật cuối.

## Flow 4: Task Queue & Sequential Execution

```text
[Backlog] --(Enqueue)--> [Queued] --(Queue Active & Không bị Dependency chặn)--> [Running]
   ^                        |                                                       |
   |                        |-- Dependency chưa Done / Thiếu approval --------> [Blocked]
   |                        '-- User Reorder (Alt+Up/Down hoặc kéo thả)            |
   |                                                                                |
   +--(User Pause / Cancel) <-------------------------------------------------------+
                                                                                    |
       +--> Agent hoàn thành & chờ duyệt --> [Review] --(Approve)--> [Done]
       |                                        '-- (Request changes) --> [Queued]
       +--> Lỗi thực thi -------------------> [Failed] --(Retry)-----> [Queued]
```

- **Sequential Execution mặc định**: Tại một thời điểm chỉ có tối đa **1 task** ở trạng thái `Running`. Khi task hiện tại chuyển sang `Review`, `Done`, `Failed`, `Blocked` hoặc bị `Paused`, hệ thống mới tự động nạp task có `Priority` cao nhất (và đủ điều kiện dependency) tiếp theo trong `Queued`.
- Khi `Queue` ở trạng thái `Paused`, các task đang `Queued` giữ nguyên vị trí nhưng không tự khởi chạy.

## Flow 5: Cấu hình Provider, Skills & MCP

1. Người dùng mở **Provider Manager** -> Chọn provider -> Nhập API key/endpoint cục bộ (key được mask `••••`, lưu cục bộ) -> Bấm `Test Connection`.
2. Kết quả trả về cập nhật trạng thái `Connected` (`Success`) hoặc `Error` (`#F87171`) kèm lỗi cụ thể.
3. Người dùng mở **Skills & MCP** -> Bật/tắt từng skill hoặc MCP server -> Xem trạng thái scope và số tool khả dụng -> Áp dụng tức thì cho các Agent session mới (hoặc thông báo reload session đang mở).
## Flow 6: Adaptive Workspace

```text
[Chọn workspace mode] -> [Lưu layout theo project + mode] -> [Khôi phục khi quay lại]
       | Coding / Agent / Management / Focus
       '-- Pin Agent Panel -> Agent status vẫn xuất hiện trên Status Bar khi panel ẩn
```

## Flow 7: Notification & Companion

```text
[Shared application event] -> [Deduplicate] -> [Toast <= 3 + History]
                                      | DND -> giữ history, không hiển thị toast
                                      '-- Error/Approval -> persistent + action/close

[Session / Failover state] -> [Orb state mapping] -> [SVG/static fallback]
```
