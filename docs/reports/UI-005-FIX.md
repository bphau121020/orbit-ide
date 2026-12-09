# UI-005-FIX Report

## Status

PARTIAL

## Summary

Đã hoàn thiện các thiếu sót UI-005 trong phạm vi prototype hiện có và bổ sung English/Vietnamese switching.
Đã sửa Agent state controls, prompt draft persistence, Command Palette, notification lifecycle và Orb state mapping.
JS syntax, design token JSON, static motion audit và Store-level regression đều đạt.
Chrome DevTools MCP không khả dụng trong phiên này nên browser runtime/accessibility/layout audit chưa thể xác minh.
Design Freeze vẫn `AWAITING_OWNER_APPROVAL`.

## Requirement Coverage

| Area | Implementation status | Verification status |
| :--- | :--- | :--- |
| Adaptive Workspace | IMPLEMENTED: mode presets, per-project layout, pin, draft persistence, status bar fallback | PARTIAL: Store-level; browser reload/geometry chưa chạy |
| Agent Workspace | IMPLEMENTED: state-aware Pause/Resume/Stop, overflow Failover/Restore, composer draft | PARTIAL: DOM keyboard flow chưa chạy |
| Model Compact/Detailed | IMPLEMENTED từ UI-005, row detail click/Enter giữ nguyên | PARTIAL: runtime interaction chưa chạy |
| Task Detail/Overflow | IMPLEMENTED: selected detail panel, primary action và secondary overflow | PARTIAL: keyboard/geometry chưa chạy |
| Command Palette | IMPLEMENTED: aliases, Quick Actions, recent command ordering, existing keyboard navigation | PARTIAL: browser event path chưa chạy |
| Notification Center | IMPLEMENTED: 3 visible, history, DND, dedupe, action-required, timer deadline/pause/cleanup | PARTIAL: live region và lifecycle cần browser audit |
| Orbit Companion | IMPLEMENTED: Idle/Working/Success/Rate limited/Switching/Error/Waiting approval/Sleep, settings, static fallback | PARTIAL: visibility/animation computed state chưa chạy |
| Motion | IMPLEMENTED: 300ms standard, 80ms press, easing, no forbidden patterns | VERIFIED bằng static audit; computed styles chưa chạy |
| Localization | IMPLEMENTED: Settings selector, persisted `settings.language`, UI label translation layer | PARTIAL: overflow hai ngôn ngữ chưa chạy ở viewport thật |

## Fixes

- `prototype/js/enhancements.js`: language preference, label translation, prompt draft persistence, notification deadline/timer cleanup, action-required routing và Orb state mapping.
- `prototype/js/views-core.js`: state-aware Agent controls, Agent overflow và composer draft rendering.
- `prototype/js/shell.js`: Command Palette aliases, Quick Actions, recent command ordering và workspace focus id.
- `prototype/styles/enhancements.css`: Agent overflow, language settings và notification action styling.
- `docs/tasks/UI-005-FIX.md`: task scope và verification contract.

## Localization

- Settings có selector `Tiếng Việt` / `English`.
- Preference lưu trong `state.settings.language`, được persist cùng state hiện tại.
- Translation chỉ tác động UI text/accessible attributes; editor, terminal, model name, file name, source code và technical identifiers được giữ nguyên.
- Không thêm dependency hoặc API dịch thuật.

## Runtime Verification

- Chrome DevTools MCP không xuất hiện trong tool inventory phiên này.
- Python HTTP server cũng không có trên host; không tự cài browser/dependency.
- Vì thiếu browser MCP, chưa xác minh được DOM assertions, computed styles, bounding boxes, console, network, font scaling, keyboard focus trap và viewport overflow runtime.

## Notification & Orb Lifecycle

- Notification success/info có deadline 5 giây; hover/focus pause và resume theo thời gian còn lại.
- Dismiss/clear history dọn timer; `beforeunload` dọn timer còn lại.
- Dedupe giữ history và tăng count; action button điều hướng đến Agent/Provider.
- Orb có state Sleep khi document hidden, không animation khi hidden/reduced motion, không gọi AI/API.

## Accessibility

- Agent controls chỉ xuất hiện theo trạng thái phù hợp; Stop chỉ xuất hiện khi session còn active.
- Model row, workspace selector, language selector, notification action/close có accessible path.
- Chưa tuyên bố đạt toàn bộ WCAG 2.2 AA do chưa có browser runtime audit.

## Motion Audit

- `node --check`: PASS.
- Static search không phát hiện `transition: all`, `setInterval`, `will-change` hoặc animation `infinite`: PASS.
- `DESIGN_TOKENS.json` parse được: PASS.
- Computed transition audit cho từng component: CHƯA XÁC MINH do thiếu Chrome DevTools MCP.

## Regression Tests

- Store-level Node VM regression: `STATE_REGRESSION_OK`.
- Đã kiểm tra routing mode, Zero Cost Lock fallback, task creation, layout update và language persistence.
- Queue/failover source logic không bị thay đổi ngoài presentation/event consumer.
- Browser targeted regression chưa chạy.

## Performance

- CLI measurement sau UI-005-FIX: prototype gồm `16` files, tổng `232,586` bytes.
- Không có runtime performance trace, long-task measurement hoặc network capture.
- Không suy diễn performance native Rust từ HTML prototype.

## Deviations

- Một số legacy strings còn cần rà visual overflow trong cả hai ngôn ngữ bằng browser thật.
- Translation layer DOM được dùng để tái sử dụng implementation hiện có, không tạo framework localization mới.

## Blockers

- Chrome DevTools MCP không khả dụng trong phiên hiện tại; chưa thể xác minh browser runtime acceptance criteria.
- Product Owner vẫn cần manual visual review trước khi chuyển Design Freeze.

## Manual Review

Mở `http://127.0.0.1:4173/` bằng server tĩnh phù hợp và kiểm tra hai ngôn ngữ, bốn workspace modes, prompt draft, Notification Center, Orb lifecycle, Compact/Detailed model, Task overflow, Command Palette và viewport 1280x720/1440x900/1920x1080.

## Design Freeze Status

AWAITING_OWNER_APPROVAL
