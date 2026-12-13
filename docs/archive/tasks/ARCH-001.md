# ARCH-001 — Zed Source & Architecture Investigation

## Objective

Nghiên cứu source code Zed, GPUI và môi trường Windows để xác định phương án xây dựng Orbit IDE native tối ưu.

## Điều kiện tiên quyết (đã thoả)

- Design Freeze v1.3.0 (`Monolith Fluid Experience`): `APPROVED` bởi Product Owner.
- Verification debt của prototype HTML: `ACCEPTED`.
- `UI-005`, `UI-005-FIX`: giữ nguyên lịch sử `PARTIAL`.
- `UI-005-QA`: giữ nguyên `BLOCKED`.
- `ARCH-001`: được phép bắt đầu.

## Phạm vi

1. Environment audit trên Windows thực tế (không cài đặt system dependency, không đổi PATH).
2. Upstream source investigation: repository, revision, cấu trúc, license boundary.
3. Crate & subsystem mapping (30 subsystem theo đặc tả).
4. So sánh 3 phương án kiến trúc A/B/C.
5. Local-first reduction (tắt/tách collaboration, cloud sync, login, telemetry, auto update, hosted AI).
6. Native UI handoff: ánh xạ Monolith Fluid Experience v1.3.0 sang GPUI.
7. AI integration points và khoảng trống cho Orbit AI Gateway.
8. Build feasibility (metadata check, không full build).
9. Performance baseline plan (phương pháp, không số liệu giả).
10. Verification debt mapping sang subsystem native.

## Deliverables

- `docs/tasks/ARCH-001.md`
- `docs/architecture/ENVIRONMENT_AUDIT.md`
- `docs/architecture/ZED_SOURCE_MAP.md`
- `docs/architecture/ARCHITECTURE_OPTIONS.md`
- `docs/architecture/NATIVE_UI_MAPPING.md`
- `docs/architecture/AI_INTEGRATION_POINTS.md`
- `docs/architecture/BUILD_FEASIBILITY.md`
- `docs/architecture/VERIFICATION_DEBT.md`
- `docs/reports/ARCH-001.md`
- Cập nhật: `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/design/DESIGN_FREEZE.md`, `docs/design/FEATURE_TRACEABILITY.md`

## Acceptance Criteria

- Mỗi kết luận có mức xác minh rõ: `Verified from source`, `Verified from official documentation`, `Verified locally`, `Estimated`, `Not tested`.
- Không suy đoán tên crate; mọi crate/module đều có source path thực tế.
- Không tuyên bố Zed build thành công khi chưa build.
- Không chốt quyết định kiến trúc cuối cùng thay Product Owner.
- Không triển khai source code Orbit, không sửa upstream, không sửa prototype.

## Restrictions

Không full build, không `cargo clean`, không cài dependency, không gọi AI API, không yêu cầu secret, không screenshot, không commit/push/deploy, không bắt đầu ARCH-002.

## Next Task

`ARCH-002` — Orbit Architecture & Technical Specification (chỉ bắt đầu sau khi Product Owner chọn phương án kiến trúc và xử lý build prerequisites).
