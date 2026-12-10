# UPSTREAM_BASELINE — CORE-001

## REBUILD-001 actual provenance evidence

The historical fork path was unavailable during M0-RECOVERY-001. REBUILD-001 rebuilt from the official remote `https://github.com/zed-industries/zed.git` using tag `v1.31.0`, which resolved to commit `d62d34e7670e83f6972ce583a54530bab66e8d9e`.

- Fresh shallow staging checkout: `.tmp/zed-v1.31.0-rebuild-01`.
- Upstream tracked file inventory: 4,424.
- Upstream Cargo.lock SHA-256 before integration: `2FC9E01E17EB5A88C720E889962DBF6FCA82EA21E371595BD2B55947463D9A1D`.
- `rust-toolchain.toml`: channel `1.100.0`, profile `minimal`, upstream component/target declarations preserved.
- Metadata after integration: 265 packages/workspace members, `zed` and `orbit_agent` present.
- Current integrated Cargo.lock differs from upstream only by the local `orbit_agent` package entry; current SHA-256 `9136ADB3828FB88468175DE5624840E20A7A4F1DB94D94769059F13552D127C8`.

The reconstructed tree is official upstream plus documented local integration and is not claimed identical to the missing historical fork.

## 1. Nguồn upstream

| Hạng mục | Giá trị | Mức xác minh |
| :--- | :--- | :--- |
| Repository | github.com/zed-industries/zed | Verified from official documentation |
| Tag / SHA | v1.31.0 / d62d34e7670e83f6972ce583a54530bab66e8d9e | Verified locally (git describe, git rev-parse) |
| Thư mục research | `d:\HAUBP\research\zed-v1.31.0` | Verified locally |
| Thư mục fork local | `d:\projects\orbit_ide\native` | Verified locally |
| Cách lấy | `git clone --depth 1 --branch v1.31.0 --single-branch` (sau đó copy tracked files) | Verified locally |
| Số tracked files | 4424 file | Verified locally (git ls-files) |
| Số crate trong workspace | 255 crate | Verified locally |
| License files | LICENSE-APACHE, LICENSE-GPL | Verified locally |
| Rust toolchain pin | channel 1.100.0, profile minimal | Verified from source (rust-toolchain.toml) |
| Windows support | Có crate gpui_windows, có release Windows chính thức | Verified from source + official docs |

## 2. Phương pháp tạo local fork

1. Xác minh upstream source tồn tại tại `d:\HAUBP\research\zed-v1.31.0` và revision khớp với ARCH-002.
2. Tạo thư mục `d:\projects\orbit_ide\native`.
3. Copy toàn bộ tracked files từ upstream (tham chiếu qua `git ls-files`) vào native workspace, loại trừ `.git/`, `target/`, và các file untracked.
4. Không tạo nested Git repository trong native workspace.
5. Không commit hoặc push.
6. Giữ nguyên upstream research directory (`d:\HAUBP\research\zed-v1.31.0`) không bị sửa.

## 3. Source integrity evidence

- Upstream working tree sạch (không có thay đổi chưa commit).
- Revision khớp đúng với ARCH-002 (d62d34e...).
- License files được giữ nguyên trong fork local.
- Cargo.toml, Cargo.lock, rust-toolchain.toml được giữ nguyên.
- Không có build artifacts, target directory, local credentials được copy.

## 4. Workspace structure (sau khi thêm orbit_core)

| Path | Mô tả |
| :--- | :--- |
| `native/Cargo.toml` | Workspace manifest, đã thêm `crates/orbit_core` |
| `native/Cargo.lock` | Lockfile từ upstream, chưa thay đổi dependency |
| `native/rust-toolchain.toml` | Toolchain pin channel 1.100.0 |
| `native/crates/orbit_core/Cargo.toml` | Manifest crate mới |
| `native/crates/orbit_core/src/orbit_core.rs` | Source crate mới |
| `native/crates/*` | 255 crate upstream (không sửa) |
| `native/assets/` | Assets từ upstream (không sửa) |

## 5. Unverified assumptions

- Cargo.lock chưa cần cập nhật (orbit_core không có third-party dependencies), nhưng lockfile verification pending khi build tại nhà.
- Workspace membership chưa verify bằng cargo (chưa build trên máy công ty).
