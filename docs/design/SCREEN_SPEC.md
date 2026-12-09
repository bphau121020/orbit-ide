# Orbit IDE — Screen Specifications (10 Screens)

Mọi màn hình áp dụng token **Monolith Refined — Soft Precision** từ `docs/design/DESIGN_TOKENS.json` (`v1.2.0`), ưu tiên desktop Windows (`>= 1280x720`), hỗ trợ font scaling (`90%–150%`), ellipsis/wrapping an toàn và không dùng hiệu ứng trang trí.

---

## 1. Welcome & Projects

- **Mục đích**: Điểm vào khi chưa mở workspace; mở nhanh thư mục cục bộ hoặc dự án gần đây.
- **Wireframe**:
```text
+-----------------------------------------------------------------------+
| Title Bar (38px): Orbit IDE                       [Cmd+K] [_] [□] [X] |
+-----------------------------------------------------------------------+
|                                                                       |
|   ORBIT IDE                                                           |
|   Local-first Agentic Workspace                                       |
|                                                                       |
|   [ Open Folder (Ctrl+O) ]   [ New Workspace ]   [ Settings ]         |
|                                                                       |
|   RECENT PROJECTS                                  [Search filter...] |
|   +---------------------------------------------------------------+   |
|   | orbit_ide       d:\projects\orbit_ide    main     2m ago  [x] |   |
|   | core_engine     d:\projects\core_engine  dev      2d ago  [x] |   |
|   +---------------------------------------------------------------+   |
|   SYSTEM READINESS: Providers: 2 Ready | Zero Cost Lock: ON           |
+-----------------------------------------------------------------------+
```
- **States**: `Loading`: "Scanning local projects..."; `Empty`: "No recent projects" + nút `Open Folder`; `Error`: Đường dẫn dự án không còn tồn tại -> badge `Missing` (`#F87171`) + nút `Remove` / `Relocate`; `Disabled`: Nút mở bị disable khi path không hợp lệ.
- **Keyboard**: `Up/Down` chọn project, `Enter` mở, `Del` xóa khỏi danh sách gần đây, `Ctrl+O` mở hộp thoại chọn thư mục.

---

## 2. Main Editor

- **Mục đích**: Khung làm việc code trung tâm (`Code First`), hỗ trợ mở đa tab và co giãn mọi panel.
- **Wireframe**:
```text
+-------------------------------------------------------------------------+
| Title Bar (38px): orbit_ide [v]    [> Command Palette (Ctrl+K)]  [Layout]|
+----+--------------+----------------------------------+------------------+
|    | Explorer 12px| main.rs* | DESIGN_SYSTEM.md      | Agent [Tab1][+]  |
| A  | > docs/      |----------------------------------|------------------|
| c  |   > design/  |  1 | fn main() {                 | [Activity        |
| t  |   STATUS.md  |  2 |     // Code area (#141416)  |  Timeline...]    |
| i  | AGENTS.md    |  3 | }                           |                  |
| v  |              +----------------------------------+                  |
| i  |              | TERMINAL (200px)   [+] [Trash][v]|                  |
| t  |              | > cargo check                    | [Prompt Input]   |
+----+--------------+----------------------------------+------------------+
| main* | Zero Cost: ON | Task: UI-001 | Model: Auto | 42 tok/s | Quota OK|
+-------------------------------------------------------------------------+
```
- **Thành phần**: 7 vùng bắt buộc (`Title bar`, `Activity bar`, `Collapsible sidebar`, `Multi-tab editor`, `Resizable agent panel`, `Bottom terminal panel`, `Status bar`).
- **States**: `Loading`: Mở file lớn hiện progress bar mảnh `2px` dưới Tab Bar; `Empty`: Editor chưa mở file hiện phím tắt gợi ý (`Ctrl+P` Open File, `Ctrl+K` Commands, `Ctrl+Shift+A` Agent); `Error`: Lỗi đọc file/encoding hiện inline banner trên tab kèm `Reload`; `Disabled`: Nút save disable khi file không thay đổi.
- **Resize / Collapse / Restore**: Kéo vạch `1px` giữa các vùng; double-click reset default (`240px / 360px / 200px`); thu gọn/khôi phục qua `Ctrl+B`, `` Ctrl+` ``, `Ctrl+Shift+A` hoặc nút trên Title Bar.

---

## 3. Agent Workspace

- **Mục đích**: Điều phối multi-tab AI agent theo dạng **Activity Timeline** có kiểm soát, không dùng chat bubble.
- **Wireframe**:
```text
+---------------------------------------------------+
| AGENT WORKSPACE  [Session 1*] [Session 2] [+] [x] |
| Mode: [Max Coding v]  Model: Auto  [Zero Cost ON] |
+---------------------------------------------------+
| > [v] Planning                     0.4s | 310 tok |
| > [>] Reading files (4 files)      0.2s | collapsed|
| > [v] Editing files: DESIGN.md     1.1s | +45/-3  |
| > [!] Waiting approval: Run test?                 |
|       [ Approve (Ctrl+Enter) ]  [ Reject (Esc) ]  |
| > [>] Running tools: cargo test    collapsed       |
+---------------------------------------------------+
| SUMMARY: 2 files | 1.8k in / 620 out | 3.2s |     |
| Tests: 12 Passed | Blocker: None                  |
+---------------------------------------------------+
| [ Task prompt...                   ] [Run / Pause]|
+---------------------------------------------------+
```
- **12 Trạng thái bắt buộc**: `Planning`, `Reading files`, `Editing files`, `Running tools`, `Testing`, `Waiting approval`, `Rate limited`, `Switching provider`, `Restoring checkpoint`, `Completed`, `Failed`, `Paused`.
- **Quy tắc hiển thị**: Tool output và reasoning mặc định **collapsed**. Luôn hiển thị `file changes`, `token usage`, `duration`, `test results`, `blocker` ở footer summary và trong từng step liên quan.
- **States**: `Loading`: Step hiện tại gắn badge `Info` tĩnh + elapsed timer; `Empty`: "No active agent steps" + gợi ý chọn task từ Task Queue hoặc gõ prompt; `Error`: Step chuyển `Failed` (`#F87171`), tự động mở log lỗi ngắn gọn + nút `Retry` / `Restore Checkpoint`; `Disabled`: Input prompt khóa khi đang `Waiting approval` hoặc chưa có provider khả dụng.

---

## 4. Model Intelligence

- **Mục đích**: Chọn và quản lý model minh bạch theo hiệu năng coding, độ trễ, hạn mức thực tế và độ tin cậy dữ liệu.
- **Wireframe**:
```text
+----------------------------------------------------------------------------+
| MODEL INTELLIGENCE                       Mode: [Auto|Fast|Max Coding|Eco]  |
| [Search model...]  Filter: [All Providers v] [x] Free Only  [Zero Cost: ON]|
+----------------------------------------------------------------------------+
| Model        |Provider |Bench(Src/Date)|tok/s|TTFT |Quota |Reset|Ctx |Tools|
|--------------+---------+---------------+-----+-----+------+-----+----+-----|
| Model-A [C]  |Prov-1   |74.2 (SWE 12/8)| 86  |320ms| 82%  |04:00|200k| Yes |
| Model-B [E]  |Prov-2   |68.0 (Est 12/1)| ~54 |~610 | — [U]|  —  |128k| Yes |
| Model-C [S]  |Prov-3   |61.5 (10/20 !) | 30  |900ms| 0%   |12:00| 64k| No  |
+----------------------------------------------------------------------------+
| Selected: Auto -> Model-A | Availability: Ready | Eligibility: Free        |
+----------------------------------------------------------------------------+
```
- **13 Trường dữ liệu bắt buộc**: `Model name`, `Provider`, `Coding benchmark`, `Benchmark source & thời điểm cập nhật`, `Tokens per second`, `Time to first token`, `Quota remaining`, `Reset time`, `Context window`, `Tool calling support`, `Availability`, `Free eligibility`, `Auto selection`.
- **4 Chế độ & Trust tags**: Mode `Auto | Fast | Max Coding | Eco`; tag `Confirmed [C]`, `Estimated [E]`, `Unknown [U]` (hiện `—`, cấm bịa số), `Stale [S]` (`#FBBF24`).
- **States**: `Loading`: "Fetching provider metadata..."; `Empty`: "No models match filter" + `Reset Filters`; `Error`: Provider lỗi fetch -> giữ cache kèm tag `Stale` và cảnh báo; `Disabled`: Model trả phí bị làm mờ `#5C5C66` khi `Zero Cost Lock` bật.

---

## 5. AI Observatory

- **Mục đích**: Giám sát hiệu năng AI, hạn mức, cache và lịch sử failover theo thời gian thực không gây nhiễu thị giác.
- **Wireframe**:
```text
+----------------------------------------------------------------------------+
| AI OBSERVATORY                  Range: [Session|24h|7d]  [Zero Cost: ON]   |
+----------------------------------------------------------------------------+
| [Live tok/s: 78.4] [TTFT: 340ms] [In/Out: 14.2k / 3.8k] [Ctx Use: 42% ===] |
| [Cache Hit: 64.0%] [Success Rate: 98.2%] [Task Efficiency: 1.4k tok/task]  |
+----------------------------------------------------------------------------+
| PROVIDER QUOTA & RESET TIMER                                               |
| Provider-1   [======----] 62% remaining  Confirmed   Resets in 03h 14m     |
| Provider-2   [----------]  —  Unknown    Unknown     Resets: —             |
+----------------------------------------------------------------------------+
| FAILOVER HISTORY                                                           |
| Time     | From Model -> To Model   | Reason       | Checkpoint | Outcome  |
| 20:41:12 | Model-X -> Model-A       | 429 RateLim  | ckpt-019   | Recovered|
+----------------------------------------------------------------------------+
```
- **11 Thành phần bắt buộc**: `Live token/s`, `TTFT`, `Input/output token usage`, `Context utilization`, `Provider quota`, `Reset timer`, `Cache hit rate`, `Failover history`, `Request success rate`, `Task efficiency`, `Zero Cost Lock status`.
- **Biểu đồ**: Chỉ dùng bar mảnh tĩnh hoặc sparkline đơn sắc (không animation liên tục), kèm số `tabular-nums`.
- **States**: `Loading`: Hiển thị `—` trên metric card với trạng thái `Collecting...`; `Empty`: "No requests recorded in this window"; `Error`: Không đọc được log telemetry cục bộ -> banner lỗi + nút `Retry`; `Disabled`: Điều khiển reset metric disable khi chưa có dữ liệu.

---

## 6. Task Workspace

- **Mục đích**: Quản lý hàng đợi công việc tuần tự (Sequential Execution mặc định) dưới dạng Kanban hoặc List View.
- **Wireframe**:
```text
+----------------------------------------------------------------------------+
| TASK WORKSPACE   View: [Kanban | List]   Queue: [Active | Pause Queue] [+] |
+----------------------------------------------------------------------------+
| BACKLOG   | QUEUED (2) | RUNNING (1) | BLOCKED | REVIEW | DONE | FAILED    |
|-----------|------------|-------------|---------|--------|------|-----------|
| [T-05] P2 | [T-03] P1  | [T-02] P0   | [T-04]  |        | [T-01]|          |
| Auth spec | Token sync | UI Layout   | Dep:T-02|        | Init  |          |
|           | [↑][↓][x]  | [Pause][x]  |         |        |       |          |
+----------------------------------------------------------------------------+
| Sequential Execution: ON (Max 1 running task)                              |
+----------------------------------------------------------------------------+
```
- **7 States bắt buộc**: `Backlog`, `Queued`, `Running`, `Blocked`, `Review`, `Done`, `Failed`.
- **Chức năng bắt buộc**: `Priority (P0–P3)`, `Dependency` (tự chuyển `Blocked` nếu dependency chưa `Done`), `Reorder` (kéo thả hoặc `Alt+Up/Down` trong `Queued`), `Pause`, `Resume`, `Retry` (từ `Failed`), `Cancel`.
- **States**: `Loading`: "Loading local task queue..."; `Empty`: "Task queue is empty" + `[+ Create Task]`; `Error`: Lỗi lưu file queue cục bộ hoặc phát hiện vòng lặp dependency (`Circular Dependency`) -> highlight task lỗi `#F87171`; `Disabled`: Nút `Resume` disable khi task đang `Blocked` bởi dependency.

---

## 7. Provider Manager

- **Mục đích**: Quản lý danh sách AI provider, khóa cục bộ, endpoint, chính sách free/paid và kiểm tra kết nối.
- **Wireframe**:
```text
+----------------------------------------------------------------------------+
| PROVIDER MANAGER                                          [+ Add Provider] |
+-----------------------------+----------------------------------------------+
| PROVIDERS                   | PROVIDER DETAIL: Local / OpenRouter          |
| > [●] Provider-1 (Connected)| Status: Connected (#4ADE80)  [Test Conn]     |
|   [●] Provider-2 (Warning)  | Endpoint: https://...                        |
|   [●] Local Ollama (Ready)  | API Key:  ••••••••••••8a2f   [Update Key]    |
|                             | Free Tier Only: [ON]   Timeout: [30s]        |
+-----------------------------+----------------------------------------------+
```
- **Bảo mật**: Không bao giờ hiển thị plain-text API key đã lưu; chỉ hiển thị 4 ký tự cuối hoặc mask hoàn toàn.
- **States**: `Loading`: Nút `Test Conn` chuyển `[Testing...]`; `Empty`: "No providers configured" + `[+ Add Provider]`; `Error`: Lỗi xác thực/mạng hiển thị HTTP status + thông điệp không lộ secret; `Disabled`: Nút `Test Conn` disable khi thiếu endpoint hoặc key bắt buộc.

---

## 8. Skills & MCP

- **Mục đích**: Bật/tắt và kiểm tra cấu hình Skills cục bộ và MCP servers cung cấp năng lực cho Agent.
- **Wireframe**:
```text
+----------------------------------------------------------------------------+
| SKILLS & MCP                                       Tabs: [Skills | MCP]    |
| [Filter by name...]                                    [Reload Discovery]  |
+----------------------------------------------------------------------------+
| Name          | Scope   | Status    | Capabilities / Tools         | Toggle|
|---------------+---------+-----------+------------------------------+-------|
| ui-ux-pro-max | Global  | Active    | Design system, UX rules      | [ON]  |
| context7      | MCP     | Connected | resolve-library-id, query    | [ON]  |
| playwright    | MCP     | Lazy      | browser automation (20+ tools)| [OFF]|
+----------------------------------------------------------------------------+
```
- **States**: `Loading`: "Discovering local skills & MCP..."; `Empty`: "No skills or MCP servers found"; `Error`: MCP server failed to start -> badge `Error` (`#F87171`) + nút `View Log` (collapsed inline); `Disabled`: Toggle khóa với skill hệ thống bắt buộc (nếu có).

---

## 9. Settings

- **Mục đích**: Cấu hình toàn bộ hành vi local-first, editor, routing mặc định, zero-cost policy, checkpoint và accessibility.
- **Wireframe**:
```text
+----------------------------------------------------------------------------+
| SETTINGS                                     [Search settings...]          |
+-------------------------+--------------------------------------------------+
| CATEGORIES              | GENERAL & AI ROUTING                             |
| > General & Workspace   | Zero Cost Lock (Block paid models)     [ON]      |
|   Editor & Typography   | Default Routing Mode            [Auto       v]   |
|   AI & Failover         | Sequential Task Execution       [ON]             |
|   Keybindings           | Reduced Motion                  [System     v]   |
|   Data & Checkpoints    | Auto Checkpoint before edit     [ON]             |
+-------------------------+--------------------------------------------------+
```
- **States**: `Loading`: "Loading local settings..."; `Empty`: "No settings match query" + `Clear Search`; `Error`: Validation error inline dưới field (ví dụ số không hợp lệ); `Disabled`: Các mục phụ thuộc setting cha bị disable và giải thích lý do.

---

## 10. Command Palette

- **Mục đích**: Điều hướng nhanh bằng bàn phím giữa 10 màn hình, lệnh IDE, file, task và model.
- **Wireframe**:
```text
+---------------------------------------------------------------+
| > switch model                                                |
+---------------------------------------------------------------+
| > Model Intelligence: Switch Routing Mode        Ctrl+Shift+M |
| > View: Open AI Observatory                      Ctrl+Shift+Y |
| > Task: Pause Active Queue                                    |
| > Panel: Toggle Agent Workspace                  Ctrl+Shift+A |
+---------------------------------------------------------------+
| Prefix: > Command  @ File  # Task/Model       [↑↓] [↵] [Esc]  |
+---------------------------------------------------------------+
```
- **States**: `Loading`: "Indexing workspace files..."; `Empty`: "No matching items"; `Error`: Lệnh thực thi thất bại -> đóng hoặc hiện inline error banner trong palette; `Disabled`: Lệnh yêu cầu workspace đang mở hiển thị chữ `#5C5C66` với nhãn `(Requires workspace)`.
## v1.3.0 Fluid Experience Additions

- Title Bar: Workspace Mode Picker, pin Agent Panel và toggle Activity Bar expanded; control có accessible name và tooltip.
- Activity Bar: icon-only mặc định, expanded hiển thị text label; active indicator giữ `aria-current`.
- Agent Panel: khi bị ẩn, Status Bar hiển thị session status; pin giữ panel khi chuyển view.
- Model Intelligence: Compact mặc định với Model, Provider, Coding score, Speed, Quota, Availability, Eligibility; Detailed giữ bảng 13 cột; row mở Model Detail.
- Task Workspace: action phụ gom vào overflow menu, detail card vẫn là vùng xem chi tiết; Kanban/List và sequential execution giữ nguyên.
- Notification Center: góc dưới phải, tối đa ba toast, history và DND cùng shared layer.
- Welcome/Agent: Orb đặt ở vùng riêng, kích thước small/medium/large, không phủ editor text hoặc control.
