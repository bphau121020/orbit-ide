# UI-005-FIX — Verification & Localization Completion

## Objective

Hoàn thiện các điểm còn thiếu của UI-005 trong phạm vi hiện có, bổ sung English/Vietnamese switching và xác minh bằng CLI/runtime logic mà không tự tuyên bố PASS cho browser audit chưa chạy.

## Implemented Scope

- Localization selector trong Settings, lưu `settings.language` qua LocalStorage và cập nhật UI labels.
- Agent Pause/Resume/Stop theo session state; Failover/Restore Checkpoint trong overflow.
- Prompt draft persist và focus restoration cho workspace mode/composer.
- Command Palette alias, Quick Actions và recent commands.
- Notification action-required, action routing, timer deadline/pause/resume và cleanup.
- Orb state mapping bổ sung Success, Error, Sleep, Waiting approval và visibility fallback.

## Verification Scope

- JS syntax, token JSON và static motion audit.
- Store-level regression cho routing, Zero Cost Lock, task creation, layout và language persistence.
- Browser DevTools MCP, computed styles, viewport geometry, console/network và accessibility runtime chỉ được đánh dấu VERIFIED khi tool khả dụng.
