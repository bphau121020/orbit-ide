# IMPLEMENTATION_ROADMAP — ARCH-002

## 1. Nguyên tắc

- Vertical milestones, không tạo hàng loạt empty crate/placeholder subsystem.
- Giới hạn lượng uncompiled code.
- M0 phải được build xác minh tại nhà trước khi mở rộng sang các integration milestone phụ thuộc sâu vào upstream.
- Các domain specification và test fixtures độc lập có thể chuẩn bị trước.

## 2. Milestones

| Milestone | Scope | Dependencies | Expected source changes | Acceptance criteria | Static verification | Deferred compilation | Deferred runtime | Rollback | Home gate |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| M0 — Fork Foundation | Fork Zed v1.31.0, Orbit workspace, orbit_core crate | Zed source, toolchain | `native/`, `native/crates/orbit_core/`, `native/Cargo.toml` | Local fork tạo thành công, orbit_core có identity/policy/revision, 6 unit tests đã viết | Cargo metadata (chưa chạy) | cargo check (DEFERRED_HOME) | App launch (DEFERRED_HOME) | Revert to Zed | Build thành công tại nhà |
| M1 — Native Shell & Editor | GPUI shell, editor, terminal, settings, theme | M0, Zed editor/gpui | Orbit UI crates | Editor mở file | Static review | cargo check | Editor smoke test | Revert M0 | Launch tại nhà |
| M2 — AI Gateway Vertical Slice | Gateway, provider adapter (OpenRouter mock) | M1, language_models | orbit_ai, orbit_models | Mock stream response | Static review | cargo check | Mock gateway test | Revert M1 | Mock test tại nhà |
| M3 — Model Intelligence & Routing | Model registry, routing, Zero Cost Lock | M2 | orbit_models, orbit_ai | Routing decision | Static review | cargo check | Routing unit test | Revert M2 | Unit test tại nhà |
| M4 — Agent Integration & Task Queue | Agent session, task queue, checkpoints | M3 | orbit_agent, orbit_tasks | Task chạy xong | Static review | cargo check | Agent integration test | Revert M3 | Integration test tại nhà |
| M5 — Native Experience | Custom UI panels, notification, Orb | M4 | orbit_ui | UI hiển thị đúng | Static review | cargo check | UI verification debt | Revert M4 | UI test tại nhà |
| M6 — Optimization & Daily Driver | Performance, polish, local-first | M5 | Tất cả | Idle RAM/CPU target | Static review | cargo check | Performance baseline | Revert M5 | Benchmark tại nhà |

## 3. Rollback strategy

Mỗi milestone có thể rollback về milestone trước nếu build/check fail tại nhà. Không merge code chưa compile vào main branch.

## 4. Unverified assumptions

- Dung lượng build artifacts, thời gian build chưa xác định (Estimated).
- M0 build chưa thử (máy công ty thiếu toolchain).
