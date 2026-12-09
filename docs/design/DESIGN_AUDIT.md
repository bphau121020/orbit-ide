# Orbit IDE — Design & Prototype Audit (`UI-003`)

## 1. Design Consistency Audit

| Hạng mục | Kết quả kiểm toán | Chi tiết / Hành động |
| :--- | :--- | :--- |
| Design Tokens v1.1.0 | Đạt | `DESIGN_TOKENS.json` khớp 100% với `tokens.css` (`#090909`..`#292929`, `#8A8A8A`, `#737373`, `#EDEDED`). |
| CSS Custom Properties | Đã sửa 4 điểm | Đã chuyển `.tok-*` trong `views.css` và SVG strokes trong `views-ai.js` sang CSS variables; bỏ `#D4D4D4` ở `.btn-primary:hover`. |
| Typography & Font Scaling | Đã sửa 1 điểm | Sửa `font-size:16px` cứng tại `views-ops.js` sang `calc(16px * var(--font-scale))`; toàn bộ scale còn lại dùng biến `--text-*`. |
| Spacing & Geometry | Đạt | Tuân thủ thang `4/8/12/16/24/32px`, radius `4/6/8px`, border `1px`, icon `16px`. |
| Component States | Đạt | Đầy đủ `default`, `hover`, `active`, `focus-visible`, `disabled`, `loading`, `empty`, `error`. |
| Semantic Colors | Đạt | `#4ADE80`, `#FBBF24`, `#F87171`, `#60A5FA` chỉ dùng cho trạng thái kèm nhãn/dot/icon. |
| Icon Consistency | Đạt | Toàn bộ icon là Local SVG `16x16` (`assets/icons.js`), không dùng emoji hay thư viện ngoài. |
| Panel Hierarchy | Đạt | Đủ 7 vùng shell với min/default/max và collapse/restore đúng đặc tả. |
| Focus Indicators | Đạt | `:focus-visible` dùng `2px solid var(--border-focus)` (`#EDEDED`). |
| Reduced Motion | Đạt | Hỗ trợ cả `@media (prefers-reduced-motion: reduce)` và `[data-reduced-motion="true"]` (`0ms`). |
| Font Scaling | Đạt | Hỗ trợ `--font-scale` (`0.9 / 1.0 / 1.1 / 1.25`) cập nhật tức thì từ Settings. |

## 2. Interaction & Edge-Case Audit (14 Cases)

| # | Edge Case | Phát hiện ban đầu | Khắc phục & Trạng thái sau kiểm thử |
| :--- | :--- | :--- | :--- |
| 1 | Không còn model miễn phí khả dụng | `selectedModelId` giữ giá trị cũ, dropdown rỗng | Clear `selectedModelId = null`, hiện option `Không có model khả dụng` (**PASS**) |
| 2 | Quota unknown hoặc stale | Đã hiển thị `Unknown`/`—` và badge `Stale` | Giữ nguyên, xác minh trên Chrome (**PASS**) |
| 3 | Tất cả provider bị disable | Status bar giữ tên model cũ | Clear `selectedModelId = null`, Status bar hiển thị `None` (**PASS**) |
| 4 | Không tìm thấy benchmark | Hiển thị `—` và `Unknown` | Xác minh trên Chrome (**PASS**) |
| 5 | Failover không có model thay thế | `failoverStatusText` chưa cập nhật thông báo lỗi | Cập nhật status text + toast lỗi + `sess.status = 'Failed'` (**PASS**) |
| 6 | Task bị dependency block | `T-104` giữ `Blocked`, nút Start disabled | Xác minh trên Chrome (**PASS**) |
| 7 | Dependency cycle | Chưa kiểm tra cycle khi edit task | Bổ sung `hasDependencyCycle()` DFS từ chối cycle + toast lỗi (**PASS**) |
| 8 | Pause/cancel task đang chạy | `Pause` bị `advanceSequentialQueue` bật chạy lại ngay | `Pause` bật `queuePaused = true`; `Cancel` chuyển `Backlog` và nạp task kế (**PASS**) |
| 9 | Reload khi task đang chạy | Giữ nguyên trạng thái từ `LocalStorage` | Xác minh sau reload Chrome (**PASS**) |
| 10 | LocalStorage không hợp lệ | Chưa chặn array `[]` và width sai kiểu/ngoài biên | Gia cố validate kiểu & clamp kích thước trong `loadState()` (**PASS**) |
| 11 | Queue rỗng | List View hiện `tbody` trống | Bổ sung `.empty-state` cho List View (**PASS**) |
| 12 | Model list rỗng | Đã có `.empty-state` | Xác minh khi `models = []` (**PASS**) |
| 13 | Provider connection error mô phỏng | `Test Connection` luôn báo thành công | Mô phỏng lỗi khi endpoint trống/sai prefix/`invalid`/`error`/`fail` (**PASS**) |
| 14 | Keyboard focus sau khi đóng modal | Click `<svg>` nút `X` không đóng; `onBackdrop` bị leak | Dùng `.closest('[data-modal-close="1"]')` + gỡ listener trong `close()` (**PASS**) |

## 3. Performance Audit

- **Event listener lifecycle**: Event delegation tập trung tại `#app`, `#palette-root`, `document` (keydown). Đã khắc phục listener `onBackdrop` bị giữ lại khi đóng modal bằng `Esc`/Save trong `components.js`.
- **Timer cleanup**: Không có `setInterval`. Chỉ có `setTimeout` chuỗi 7 bước trong `runFailoverScenario()`, được quản lý qua `failoverTimers` và dọn sạch bởi `clearFailoverTimers()`.
- **DOM growth & Unnecessary rendering**: Đã tách `#palette-root` khỏi `#app` để đóng/mở/lọc Command Palette không re-render toàn bộ shell.
- **LocalStorage writes**: `notify('toast')` bỏ qua `persist()` để tránh ghi đĩa dư thừa khi hiển thị thông báo.
- **Background polling & External network**: `0` polling nền, `0` `fetch`/`XMLHttpRequest`, `0` console errors/warnings.
