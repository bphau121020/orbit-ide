# Orbit IDE — Trạng thái dự án (Status)

## Task hiện tại

- **ID**: `M0-RECOVERY-001`
- **Tên**: Workspace Integrity Audit & Safe Foundation Restoration
- **Trạng thái**: `BLOCKED (SOURCE_UNAVAILABLE)`
- **Báo cáo**: `docs/reports/M0-RECOVERY-001.md`

## Task tiếp theo

- **ID**: `BLOCKED_PENDING_SOURCE_RESTORATION`
- **Tên**: Cung cấp và xác minh Orbit native foundation
- **Trạng thái**: `BLOCKED`

## Theo dõi giai đoạn

| Giai đoạn | Task | Trạng thái | Ghi chú |
| :--- | :--- | :--- | :--- |
| Giai đoạn 0 — Khởi tạo nền tảng | `INIT-001` | `DONE (PASS)` | Báo cáo `docs/reports/INIT-001.md` |
| Giai đoạn 1 — UI/UX Design | `UI-001` | `DONE (PASS)` | Báo cáo `docs/reports/UI-001.md` |
| Giai đoạn 1 — UI/UX Design | `UI-002` | `DONE (PASS)` | Báo cáo `docs/reports/UI-002.md` |
| Giai đoạn 1 — UI/UX Design | `UI-003` | `DONE (PASS)` | Báo cáo `docs/reports/UI-003.md` |
| Giai đoạn 1 — UI/UX Design | `UI-004` | `DONE (PASS)` | Visual Refinement v1.2.0; Design Freeze: `AWAITING_OWNER_APPROVAL` (`docs/reports/UI-004.md`) |
| Giai đoạn 2 — Kiến trúc & Nền tảng cốt lõi | `ARCH-001` | `DONE (PARTIAL)` | Zed Source & Architecture Investigation; báo cáo `docs/reports/ARCH-001.md`; chưa build do thiếu toolchain Windows |
| Giai đoạn 2 — Kiến trúc & Nền tảng cốt lõi | `ARCH-002` | `DONE (PARTIAL)` | Orbit Architecture & Technical Specification; báo cáo `docs/reports/ARCH-002.md`; chưa build do thiếu toolchain Windows |
| Giai đoạn 2 — Kiến trúc & Nền tảng cốt lõi | `CORE-001` | `DONE (PARTIAL)` | Orbit Fork Foundation (M0); báo cáo `docs/reports/CORE-001.md`; local fork + orbit_core, chưa build do thiếu toolchain Windows |
| Giai đoạn 2 — Kiến trúc & Nền tảng cốt lõi | `CORE-001-FIX` | `DONE (PARTIAL)` | Foundation Integration & Safety; báo cáo `docs/reports/CORE-001-FIX.md`; APP_NAME="Orbit", bin="orbit", policy getters, chưa build do thiếu toolchain Windows |
| Giai đoạn 3 — AI Domain | `AI-DOMAIN-001` | `DONE (PARTIAL)` | `orbit_models`: registry, policy, quota và deterministic routing; báo cáo `docs/reports/AI-DOMAIN-001.md`; compile/test `DEFERRED_HOME` |
| Giai đoạn 3 — AI Research | `AI-RESEARCH-001` | `DONE (PARTIAL)` | 6 provider identities researched; domain corrections implemented; 5 authorized API paths verified, Agnes cần owner clarification; compile/test `DEFERRED_HOME` |
| Giai đoạn 3 — AI Domain | `AI-DOMAIN-002` | `DONE (PARTIAL / UNVERIFIED)` | Request/usage tracking, TTFT/TPS, bounded aggregation, scoped quota/rate-limit và Observatory read model; static review pass; compile/test `DEFERRED_HOME` |
| Giai đoạn 3 — Task Domain | `TASK-DOMAIN-001` | `DONE (PARTIAL / UNVERIFIED)` | `orbit_tasks`: lifecycle, dependency graph, sequential scheduler, attempt/cancellation/reconciliation safety và read model; compile/test `DEFERRED_HOME` |
| Giai đoạn 3 — Agent/Recovery Domain | `RECOVERY-DOMAIN-001` | `DONE (PARTIAL / UNVERIFIED)` | `orbit_agent`: checkpoint, bounded tool journal, failure classification, deterministic recovery và reconciliation boundary; compile/test `DEFERRED_HOME`; thiếu public source foundation để integration |
| Giai đoạn 0 — Recovery & Integrity | `M0-RECOVERY-001` | `BLOCKED (SOURCE_UNAVAILABLE)` | Audit xác nhận native foundation không có trong checkout/history/known backup; `orbit_agent` đã backup/hash-verified; standalone metadata/check/test pass, full integration chưa verify; report `docs/reports/M0-RECOVERY-001.md` |
| Giai đoạn 1 — UI/UX Design | `UI-005` | `PARTIAL (AWAITING MANUAL REVIEW)` | Monolith Fluid Experience v1.3.0; Design Freeze: `APPROVED` (`docs/reports/UI-005.md`) |
| Giai đoạn 1 — UI/UX Design | `UI-005-FIX` | `PARTIAL (BROWSER AUDIT BLOCKED)` | Localization và các thiếu sót UI-005 đã sửa; report `docs/reports/UI-005-FIX.md`; Chrome DevTools MCP chưa khả dụng |
| Giai đoạn 1 — UI/UX Design | `UI-005-QA` | `BLOCKED (RUNTIME AUTOMATION UNAVAILABLE)` | Browser runtime chưa thể xác minh ổn định; report `docs/reports/UI-005-QA.md`; không sửa source |


## Quy trình phát triển hiện tại

- Chính sách: `SOURCE_FIRST_BUILD_LATER`.
- Máy công ty: chỉ research, specification, source implementation, static review, manifest preparation.
- Máy cá nhân (DEFERRED_HOME): native toolchain install, cargo check/build, native execution, runtime tests, benchmarking.
- ARCH-001-POC runtime verification: `DEFERRED_HOME`.
- ARCH-002 specification: hoàn thành, chờ Product Owner review trước CORE-001.
- CORE-001: hoàn thành source implementation, chờ build verification tại máy nhà.
- AI-DOMAIN-001: hoàn thành source implementation và static review; `cargo check -p orbit_models` và `cargo test -p orbit_models` chờ chạy tại máy nhà.
- AI-RESEARCH-001: provider matrix và source corrections hoàn thành static review; runtime integration không verified; Cargo verification chờ máy nhà.
- AI-DOMAIN-002: source implementation và static review hoàn thành; không chạy Cargo; dùng chung hai verification item `AI-DOMAIN-CHECK` và `AI-DOMAIN-TEST` tại máy nhà.
- TASK-DOMAIN-001: source implementation và static review hoàn thành; không chạy Cargo; `TASK-DOMAIN-CHECK` và `TASK-DOMAIN-TEST` chờ máy nhà.
- RECOVERY-DOMAIN-001: source implementation và static review hoàn thành; không chạy Cargo; `RECOVERY-DOMAIN-CHECK` và `RECOVERY-DOMAIN-TEST` chờ máy nhà; integration với foundation public APIs là gap cần xử lý sau.
- M0-RECOVERY-001: audit và preservation hoàn thành; standalone metadata/check/test pass nhưng full foundation unavailable; dừng tại `BLOCKED_PENDING_SOURCE_RESTORATION`.
