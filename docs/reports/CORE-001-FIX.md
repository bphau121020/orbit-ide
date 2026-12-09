# CORE-001-FIX Report

## Status
Implementation: PARTIAL
Static Review: PASS
Compilation: DEFERRED_HOME
Runtime Verification: DEFERRED_HOME
Overall: UNVERIFIED

## Summary
Đã hoàn thiện foundation integration & safety của CORE-001: đổi `APP_NAME` từ "Zed" thành "Orbit" trong `crates/paths/src/paths.rs` (nguồn dữ liệu riêng, không ghi đè Zed), đổi binary name từ "zed" thành "orbit" trong `crates/zed/Cargo.toml` (để main.rs assertion pass), thêm policy getter functions vào `orbit_core`. Không tạo thêm Orbit crates, không sửa upstream research directory, không build/test trên máy công ty.

## Identity Integration
- `crates/paths/src/paths.rs`: `APP_NAME = "Orbit"` (thay vì "Zed"), comment ghi rõ lý do tránh va chạm dữ liệu Zed.
- `crates/zed/Cargo.toml`: `[[bin]] name = "orbit"` (thay vì "zed"), để `main.rs` assertion `paths::APP_NAME_LOWERCASE == CARGO_BIN_NAME` pass.
- `crates/orbit_core/src/orbit_core.rs`: giữ `APP_NAME = "Orbit"` làm metadata, thêm `LocalFirstPolicy::zero_cost_lock_enabled()`, `account_required()`, `auto_update_enabled()`.
- Single source of truth: `paths::APP_NAME` là source of truth cho data directory; `orbit_core::APP_NAME` là metadata. Không có circular dependency.
- Không đổi protocol identifiers, extension identifiers, internal crate names.
- Không đổi binary package name ngoài `[[bin]] name` cần thiết cho assertion.
## Data Isolation Matrix
| Path type | Zed default | Orbit (M0-FIX) | Source | Status |
| :--- | :--- | :--- | :--- | :--- |
| Settings dir | `%APPDATA%\Zed` | `%APPDATA%\Orbit` | `paths::config_dir()` | ENFORCED_IN_SOURCE |
| Data dir | `%LOCALAPPDATA%\Zed` | `%LOCALAPPDATA%\Orbit` | `paths::data_dir()` | ENFORCED_IN_SOURCE |
| Cache dir | `%LOCALAPPDATA%\Zed` | `%LOCALAPPDATA%\Orbit` | `paths::temp_dir()` | ENFORCED_IN_SOURCE |
| Logs dir | `%LOCALAPPDATA%\Zed\logs` | `%LOCALAPPDATA%\Orbit\logs` | `paths::logs_dir()` | ENFORCED_IN_SOURCE |
| State dir | `%LOCALAPPDATA%\Zed` | `%LOCALAPPDATA%\Orbit` | `paths::state_dir()` | ENFORCED_IN_SOURCE |
| Database dir | `%LOCALAPPDATA%\Zed\db` | `%LOCALAPPDATA%\Orbit\db` | `paths::database_dir()` | ENFORCED_IN_SOURCE |
| Extensions dir | `%LOCALAPPDATA%\Zed\extensions` | `%LOCALAPPDATA%\Orbit\extensions` | `paths::extensions_dir()` | ENFORCED_IN_SOURCE |
| Languages dir | `%LOCALAPPDATA%\Zed\languages` | `%LOCALAPPDATA%\Orbit\languages` | `paths::languages_dir()` | ENFORCED_IN_SOURCE |
| Log file | `Zed.log` | `Orbit.log` | `paths::log_file()` | ENFORCED_IN_SOURCE |
| Single instance | Zed named pipe/window | Orbit named pipe/window | `zed::windows_only_instance` | RUNTIME_VERIFICATION_PENDING |
| IPC endpoint | Zed-specific | Orbit-specific | `OpenListener` | RUNTIME_VERIFICATION_PENDING |

Tất cả path derived từ `APP_NAME` → đổi APP_NAME tự động tách namespace. Không đọc/sửa/di chuyển/xóa dữ liệu Zed thật. Không tự động migrate dữ liệu Zed.

## Local-first Enforcement Matrix
| Subsystem | Startup call site | Classification | Source path | Notes |
| :--- | :--- | :--- | :--- | :--- |
## Outbound Network Inventory
| Network path | Type | Source | Status |
| :--- | :--- | :--- | :--- |
| Telemetry events | Unwanted background | `crates/telemetry/` | POLICY_ONLY (local events, outbound unverified) |
| Auto update check | Unwanted background | `crates/auto_update/` | POLICY_ONLY (runs at startup) |
| Crash report | Unwanted background | `crates/crashes/` | POLICY_ONLY (conditional on channel) |
| Account login | User-initiated | `crates/client/` | DEFERRED_IMPLEMENTATION |
| Language server download | Required feature | `crates/languages/` | User-initiated via LSP |
| Extension download | User-initiated | `crates/extension/` | User-initiated |
| AI provider request | User-initiated | `crates/language_models/` | Provider not verified, disabled by default |
| Update channel check | Unwanted background | `crates/release_channel/` | POLICY_ONLY |

Không vô hiệu hóa toàn bộ networking mù quáng. Không thực hiện network runtime test trên máy công ty. Không thay đổi firewall/security settings.

## Changed Files
Source Orbit tạo mới: không (không tạo crate mới).
Source Orbit sửa:
- `native/crates/paths/src/paths.rs` — `APP_NAME = "Orbit"`
- `native/crates/zed/Cargo.toml` — `[[bin]] name = "orbit"`
- `native/crates/orbit_core/src/orbit_core.rs` — thêm policy getter functions

## Dependency Review
- `orbit_core` workspace membership: OK (thêm vào members và workspace.dependencies trong CORE-001).
- `paths` crate: không thêm dependency mới (hardcode "Orbit" trong paths.rs để tránh rủi ro const eval cross-crate).
- `zed` crate: không thay đổi dependency list, chỉ đổi bin name.
- Dependency direction: `orbit_core` không phụ thuộc vào crate nào; `paths` không phụ thuộc vào `orbit_core` (hiện tại).
- Manifest conventions: tuân thủ workspace edition, lints.
- Library entry point: `orbit_core` lib path OK.
- Version inheritance: `edition.workspace = true`.
- License preservation: `orbit_core` GPL-3.0-or-later, `paths` GPL-3.0-or-later, `zed` GPL-3.0-or-later.
- Cargo.lock: chưa thay đổi (orbit_core không có external dependency). Lockfile verification pending (DEFERRED_HOME).

## Static Evidence
- `main.rs` assertion: `paths::APP_NAME_LOWERCASE` = "orbit", `CARGO_BIN_NAME` = "orbit" → pass (logic verify, không compile).
- `paths::APP_NAME` = "Orbit" → tất cả data directory sử dụng namespace "Orbit".
- Không hardcode đường dẫn máy công ty.
- Không có sensitive data exposure.
- Không có unexpected file changes ngoài 3 file nêu trên.

## Test Source Prepared
Unit tests trong `native/crates/orbit_core/src/orbit_core.rs` (6 test từ CORE-001, vẫn hợp lệ):
- app_name_is_orbit, zero_cost_lock_default_is_enabled, account_not_required, auto_update_disabled, upstream_revision_is_set, environment_is_personal_use.
Không viết test chỉ kiểm tra constant rồi tuyên bố runtime enforcement. Không chạy cargo test trên máy công ty.

## First-launch Blockers
- DATA_ISOLATION_PENDING: `paths::APP_NAME` đã đổi thành "Orbit", nhưng cần verify tại launch lần đầu rằng thư mục `%APPDATA%\Orbit` được tạo thay vì `%APPDATA%\Zed`.
- SINGLE_INSTANCE_PENDING: `zed::windows_only_instance` cần verify rằng Orbit không va chạm với Zed instance đang chạy.
- OUTBOUND_NETWORK_PENDING: telemetry, auto_update, crash reporting cần verify không gửi outbound tại launch lần đầu.
- CARGO_LOCK_PENDING: Cargo.lock chưa verify bằng cargo.

## Home Verification
Cập nhật `docs/architecture/HOME_BUILD_GUIDE.md` với các bước A–H (toolchain, cargo metadata, orbit_core check/test, native build, data isolation, outbound network, first-launch, smoke test).
Cập nhật `docs/architecture/BUILD_VERIFICATION_QUEUE.md` với mục CORE-001-FIX.

## Remaining Debt
- True single source of truth (paths dùng orbit_core::APP_NAME) — có thể làm sau khi có compile test.
- Local-first enforcement runtime (crashes, auto_update, telemetry guards) — thuộc M1+.
- Zero Cost Lock enforcement — thuộc AI Gateway (M2).
- Cargo.lock verification — DEFERRED_HOME.

## Next Task
M0-HOME — Native Foundation Verification (tại máy cá nhân, sau khi cài toolchain).

| Account initialization | `client::Client::production` | DEFERRED_IMPLEMENTATION | `crates/client/` | No account required by policy, but client init runs |
| Collaboration | `collab_ui::init` | POLICY_ONLY | `crates/collab_ui/` | No code change; policy disables collab features |
| Cloud services | `client::Client` | POLICY_ONLY | `crates/client/` | User-initiated only |
| Telemetry | `telemetry::event!`, `client.telemetry()` | POLICY_ONLY | `crates/telemetry/` | Events fire locally; no outbound verified |
| Crash reporting | `crashes::init` | POLICY_ONLY | `crates/crashes/` | Conditional on release channel |
| Auto update | `auto_update::init` | POLICY_ONLY | `crates/auto_update/` | Runs at startup; policy disables |
| Hosted AI services | `language_models::init` | DEFERRED_IMPLEMENTATION | `crates/language_models/` | Provider adapters deferred to M2 |
| Authentication | `client::user::UserStore` | DEFERRED_IMPLEMENTATION | `crates/client/` | No credentials stored |
| Remote synchronization | `remote::RemoteConnectionOptions` | POLICY_ONLY | `crates/remote/` | Remote features disabled by policy |

Zero Cost Lock: policy default `true` (orbit_core), enforcement thực tế thuộc AI Gateway milestone (M2). Không xóa upstream crates. Không phá vỡ editor, workspace, terminal, Git, LSP, local diagnostics. Không tạo mock success response.

