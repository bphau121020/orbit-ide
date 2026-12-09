# UPSTREAM_STRATEGY — ARCH-002

## 1. Chiến lược Fork Zed (Option A)

Orbit là local fork của Zed v1.31.0 (commit d62d34e7670e83f6972ce583a54530bab66e8d9e), shallow clone tại `d:\HAUBP\research\zed-v1.31.0` (ngoài project Orbit, không ghi đè).

## 2. Upstream baseline tracking

| Hạng mục | Giá trị | Mức xác minh |
| :--- | :--- | :--- |
| Repository | github.com/zed-industries/zed | Verified from official documentation |
| Tag / SHA | v1.31.0 / d62d34e7670e83f6972ce583a54530bab66e8d9e | Verified locally (git describe, git rev-parse) |
| Cách lấy | `git clone --depth 1 --branch v1.31.0 --single-branch` | Verified locally |
| Thư mục research | `d:\HAUBP\research\zed-v1.31.0` | Verified locally |
| Dung lượng | 127 MB (255 crate, 1.986 file .rs, ~1.86M dòng, 1.813 package Cargo.lock) | Verified locally |
| License | 210 crate GPL-3.0-or-later (core), 37 crate Apache-2.0 (gpui*) | Verified from source (Cargo.toml) |

## 3. Local source layout (kế hoạch)

```
d:\HAUBP\source\orbit-ide-main\         # Orbit project (hiện tại)
d:\HAUBP\research\zed-v1.31.0\         # Zed upstream shallow clone (không sửa)
```

Orbit source mới nằm trong project Orbit, tham chiếu Zed qua dependency path hoặc git dependency (chưa hardcode path máy công ty vào production config).

## 4. Orbit-specific crate locations

Các crate Orbit mới nằm trong `crates/orbit_*` của project Orbit (kế hoạch, chưa tạo source).

## 5. Minimal upstream integration points

- Entry point: `crates/zed/src/main.rs` -> `zed::init(cx)` (crates/zed/src/zed.rs:189).
- Workspace init: `initialize_workspace` (crates/zed/src/zed.rs:426).
- Panels: `initialize_panels` (crates/zed/src/zed.rs:774).
- Agent panel: `initialize_agent_panel` (crates/zed/src/zed.rs:877).
- Reduce motion: `init_reduce_motion` (crates/zed/src/zed.rs:2087).
- GPUI framework: `crates/gpui/` (Apache-2.0).
- Editor: `crates/editor/`, `crates/multi_buffer/`.
- AI: `crates/language_models/`, `crates/agent/`, `crates/context_server/`.
- Persistence: `crates/db/`, `crates/sqlez/`.

## 6. Phương án đồng bộ upstream trong tương lai

- Giữ upstream revision pinned trong Cargo.toml / git dependency.
- Khi cần sync: checkout revision mới, apply Orbit patches qua git apply hoặc manual merge.
- Không tự động pull/rebase trong CI (không có CI, personal use only).
- Orbit modifications nhận diện qua comment header/file marker (không thêm comment source code theo quy tắc AGENTS.md — dùng file manifest/patch list riêng).

## 7. License và notice preservation

- Giữ nguyên LICENSE-GPL, LICENSE-APACHE của Zed.
- Thêm NOTICE_ORBIT.md liệt kê upstream crates và license tương ứng.
- 210 crate core GPL-3.0-or-later: Orbit là personal use, không phân phối → chấp nhận được, nhưng phải ghi thành quyết định (DEC-011 đã nêu).

## 8. Relative paths

- Không hardcode đường dẫn máy công ty vào production configuration.
- Các path dùng relative hoặc env var cấu hình tại runtime.
- Project có thể chuyển sang máy cá nhân theo phương thức được phép (copy source, không upload ra ngoài).

## 9. Unverified assumptions

- Cách graft crate Orbit vào Zed workspace chưa verify bằng cargo (chưa build).
- Patch apply khi Zed nâng cấp revision chưa thử.
