# M0-RECOVERY-001 — Workspace Integrity Audit & Safe Foundation Restoration

## Mục tiêu

Điều tra vì sao native foundation không có trong checkout hiện tại, bảo toàn `orbit_agent`, xác minh provenance và chỉ khôi phục foundation nếu tìm thấy source hợp lệ.

## Quyết định phạm vi

- Audit current root, Git identity, tracked/untracked/ignored files, worktrees, sparse checkout, submodules, history, reflog và stash metadata.
- Scoped discovery chỉ trong project hiện tại, local Git objects và known research path từ project documentation.
- Backup `native/Cargo.toml` và toàn bộ `orbit_agent` trước mọi restoration action.
- Không reclone upstream, không apply stash, không switch branch, không reset/clean, không tạo placeholder hoặc tái triển khai crate thiếu.
- Nếu foundation không có provenance: giữ minimal workspace, chạy standalone verification được phép và dừng ở `BLOCKED_PENDING_SOURCE_RESTORATION`.

## Acceptance boundary

Full PASS chỉ khi tìm thấy pinned Zed v1.31.0 foundation, xác minh revision/license/lockfile/toolchain, có `orbit_core`, `orbit_models`, `orbit_tasks`, bảo toàn `orbit_agent` và `cargo metadata` chạy trên full workspace.

Standalone `orbit_agent` metadata/check/test, nếu chạy được, chỉ là `STANDALONE_VERIFICATION_ONLY` và không được coi là full integration.
