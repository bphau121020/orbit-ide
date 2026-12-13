# Orbit IDE — Design Freeze Gate

## Trạng thái hiện tại

**`Design Freeze Status: APPROVED`** (Product Owner)

> Design baseline: **Monolith Fluid Experience v1.3.0**. `ARCH-001` đã được phép bắt đầu. Quy tắc bắt buộc (#14): UI/UX phải được duyệt trực tiếp bởi Product Owner trước khi triển khai sản phẩm chính thức.

## Phạm vi tài liệu đề xuất đóng băng (Baseline v1.3.0)

1. `docs/design/DESIGN_BRIEF.md` — Định hướng **Monolith Fluid Experience** (`v1.3.0`).
2. `docs/design/DESIGN_TOKENS.json` (`v1.3.0`) — Bảng màu, typography scale, spacing, radius `4–12px`, transitions `300ms`, font scaling `0.9–1.5`, reduced motion `0ms`.
3. `docs/design/DESIGN_SYSTEM.md` — Phân tầng 4 bề mặt, quy tắc overflow & kiểm toán WCAG 2.1 AA/AAA trên nền v1.3.0.
4. `docs/design/INFORMATION_ARCHITECTURE.md` — 10 màn hình, điều hướng bàn phím và quy tắc resize/collapse.
5. `docs/design/UX_FLOWS.md` — Vòng đời 12 trạng thái Agent, Automatic Failover, Sequential Task Queue.
6. `docs/design/COMPONENTS.md` — Đặc tả primitive & domain components v1.3.0.
7. `docs/design/SCREEN_SPEC.md` — Wireframe và đặc tả chi tiết 10 màn hình v1.3.0.
8. `docs/design/PROTOTYPE.md` & `prototype/` — Interactive UI Prototype đã qua Visual Refinement & Stress Overflow Verification (`UI-004`, `UI-005`).
9. `docs/design/DESIGN_AUDIT.md`, `docs/design/NATIVE_HANDOFF.md`, `docs/design/FEATURE_TRACEABILITY.md`.

## Điều kiện mở khóa `DESIGN_FROZEN` & `ARCH-001`

- Product Owner đã phê duyệt Design Freeze v1.3.0 (baseline Monolith Fluid Experience).
- `ARCH-001` đã bắt đầu và hoàn tất báo cáo `docs/archive/reports/ARCH-001.md` (trạng thái `PARTIAL` do chưa build native).
- Nếu có yêu cầu chỉnh sửa từ Product Owner, tạo task bổ sung xác định rõ phạm vi trước khi chuyển trạng thái sang `DESIGN_FROZEN`.
## UI-005 v1.3.0 Review Gate

- Trạng thái: `APPROVED` (Design Freeze v1.3.0).
- Phạm vi đã Product Owner duyệt: Workspace Mode Picker, expanded Activity Bar, Notification Center, Orb placement và Compact Model table.
- Không xem prototype HTML là bằng chứng cho performance native Rust.

## UI-005-FIX Gate

- Requirement coverage và Store-level regression đã được bổ sung trong `docs/archive/reports/UI-005-FIX.md`.
- Browser runtime audit và Product Owner visual review vẫn bắt buộc trước `DESIGN_FROZEN`.
3. `docs/design/DESIGN_SYSTEM.md` — Phân tầng 4 bề mặt, quy tắc overflow & kiểm toán WCAG 2.1 AA/AAA trên nền v1.2.0.
4. `docs/design/INFORMATION_ARCHITECTURE.md` — 10 màn hình, điều hướng bàn phím và quy tắc resize/collapse.
5. `docs/design/UX_FLOWS.md` — Vòng đời 12 trạng thái Agent, Automatic Failover, Sequential Task Queue.
6. `docs/design/COMPONENTS.md` — Đặc tả primitive & domain components v1.2.0.
7. `docs/design/SCREEN_SPEC.md` — Wireframe và đặc tả chi tiết 10 màn hình v1.2.0.
8. `docs/design/PROTOTYPE.md` & `prototype/` — Interactive UI Prototype đã qua Visual Refinement & Stress Overflow Verification (`UI-004`).
9. `docs/design/DESIGN_AUDIT.md`, `docs/design/NATIVE_HANDOFF.md`, `docs/design/FEATURE_TRACEABILITY.md`.

## Điều kiện mở khóa `DESIGN_FROZEN` & `ARCH-001`

- Product Owner trực tiếp trải nghiệm `prototype/` theo checklist `Manual Review` trong `docs/archive/reports/UI-002.md` và xác nhận duyệt UI/UX.
- Nếu có yêu cầu chỉnh sửa từ Product Owner, tạo task bổ sung xác định rõ phạm vi trước khi chuyển trạng thái sang `DESIGN_FROZEN`.
## UI-005 v1.3.0 Review Gate

- Trạng thái: `AWAITING_OWNER_APPROVAL`.
- Phạm vi cần Product Owner duyệt bằng mắt: Workspace Mode Picker, expanded Activity Bar, Notification Center, Orb placement và Compact Model table.
- Không xem prototype HTML là bằng chứng cho performance native Rust.

## UI-005-FIX Gate

- Requirement coverage và Store-level regression đã được bổ sung trong `docs/archive/reports/UI-005-FIX.md`.
- Browser runtime audit và Product Owner visual review vẫn bắt buộc trước `DESIGN_FROZEN`.
## UI-011 — Monolith v2.0 visual review status

`DRAFT_PENDING_VISUAL_APPROVAL`. This is a proposed visual layer over the approved Monolith v1.3 functionality and native architecture. It does not replace or close the v1.3 Design Freeze; no v2.0 Design Freeze is declared until Product Owner visual review and browser acceptance are complete.
