# Orbit IDE — Design Freeze Gate

## Trạng thái hiện tại

**`Design Freeze Status: AWAITING_OWNER_APPROVAL`**

> Quy tắc bắt buộc (#14): UI/UX phải được duyệt trực tiếp bởi Product Owner trước khi triển khai sản phẩm chính thức. Không tự động chuyển trạng thái sang `DESIGN_FROZEN` và không bắt đầu giai đoạn Rust / Zed implementation (`ARCH-001`) khi chưa có xác nhận phê duyệt.

## Phạm vi tài liệu đề xuất đóng băng (Baseline v1.2.0)

1. `docs/design/DESIGN_BRIEF.md` — Định hướng **Monolith Refined — Soft Precision** (`v1.2.0`).
2. `docs/design/DESIGN_TOKENS.json` (`v1.2.0`) — Bảng màu zinc dịu mắt (`#141416`..`#303035`), typography scale, spacing, radius `4–12px`, transitions `80–180ms`, font scaling `0.9–1.5`, reduced motion.
3. `docs/design/DESIGN_SYSTEM.md` — Phân tầng 4 bề mặt, quy tắc overflow & kiểm toán WCAG 2.1 AA/AAA trên nền v1.2.0.
4. `docs/design/INFORMATION_ARCHITECTURE.md` — 10 màn hình, điều hướng bàn phím và quy tắc resize/collapse.
5. `docs/design/UX_FLOWS.md` — Vòng đời 12 trạng thái Agent, Automatic Failover, Sequential Task Queue.
6. `docs/design/COMPONENTS.md` — Đặc tả primitive & domain components v1.2.0.
7. `docs/design/SCREEN_SPEC.md` — Wireframe và đặc tả chi tiết 10 màn hình v1.2.0.
8. `docs/design/PROTOTYPE.md` & `prototype/` — Interactive UI Prototype đã qua Visual Refinement & Stress Overflow Verification (`UI-004`).
9. `docs/design/DESIGN_AUDIT.md`, `docs/design/NATIVE_HANDOFF.md`, `docs/design/FEATURE_TRACEABILITY.md`.

## Điều kiện mở khóa `DESIGN_FROZEN` & `ARCH-001`

- Product Owner trực tiếp trải nghiệm `prototype/` theo checklist `Manual Review` trong `docs/reports/UI-002.md` và xác nhận duyệt UI/UX.
- Nếu có yêu cầu chỉnh sửa từ Product Owner, tạo task bổ sung xác định rõ phạm vi trước khi chuyển trạng thái sang `DESIGN_FROZEN`.
## UI-005 v1.3.0 Review Gate

- Trạng thái: `AWAITING_OWNER_APPROVAL`.
- Phạm vi cần Product Owner duyệt bằng mắt: Workspace Mode Picker, expanded Activity Bar, Notification Center, Orb placement và Compact Model table.
- Không xem prototype HTML là bằng chứng cho performance native Rust.

## UI-005-FIX Gate

- Requirement coverage và Store-level regression đã được bổ sung trong `docs/reports/UI-005-FIX.md`.
- Browser runtime audit và Product Owner visual review vẫn bắt buộc trước `DESIGN_FROZEN`.
