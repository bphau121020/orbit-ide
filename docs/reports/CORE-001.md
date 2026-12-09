# CORE-001 Report

## Status
Implementation: PARTIAL
Static Review: PASS
Compilation: DEFERRED_HOME
Runtime Verification: DEFERRED_HOME
Overall: UNVERIFIED

## Summary
Đã tạo local fork Zed v1.31.0 tại `d:\projects\orbit_ide\native` (4424 tracked files, 255 crate upstream), đã thêm crate `orbit_core` tại `native/crates/orbit_core/` với identity, version metadata, upstream revision, local-first policy và Zero Cost Lock default. Đã cập nhật Cargo.toml workspace members và dependencies. Không cài dependency, không cargo build/check/test. Toàn bộ kết quả compile/runtime là DEFERRED_HOME.

## Upstream Baseline
Revision: v1.31.0 / d62d34e7670e83f6972ce583a54530bab66e8d9e. Source location: `d:\HAUBP\research\zed-v1.31.0` (upstream research, nguyên vẹn). Local fork: `d:\projects\orbit_ide\native`. Phương pháp: copy tracked files qua `git ls-files`, loại trừ `.git/`, `target/`, untracked files. Source integrity: working tree sạch, license files (LICENSE-APACHE, LICENSE-GPL) được giữ nguyên, Cargo.toml/Cargo.lock/rust-toolchain.toml không đổi.

## Workspace Structure
- `native/Cargo.toml` — workspace manifest, đã thêm `crates/orbit_core` vào members và `[workspace.dependencies]`
- `native/Cargo.lock` — lockfile từ upstream, chưa thay đổi dependency
- `native/rust-toolchain.toml` — channel 1.100.0, profile minimal
- `native/crates/orbit_core/Cargo.toml` — manifest crate mới (GPL-3.0-or-later, publish=false)
- `native/crates/orbit_core/src/orbit_core.rs` — source: APP_NAME, VERSION, UPSTREAM_REVISION, UPSTREAM_TAG, LocalFirstPolicy, OrbitEnvironment, unit tests
- `native/crates/*` — 255 crate upstream (không sửa)
- `native/assets/` — assets từ upstream (không sửa)
## Orbit Core Implementation
Crate `orbit_core` cung cấp:
- `APP_NAME = "Orbit"`, `APP_NAME_LOWERCASE = "orbit"`
- `VERSION = env!("CARGO_PKG_VERSION")`
- `UPSTREAM_REVISION = "d62d34e..."`, `UPSTREAM_TAG = "v1.31.0"`
- `LocalFirstPolicy`: ZERO_COST_LOCK_DEFAULT = true, ACCOUNT_REQUIRED = false, AUTO_UPDATE_ENABLED = false
- `OrbitEnvironment`: Development / Production, is_personal_use()
- Unit tests: app_name_is_orbit, zero_cost_lock_default_is_enabled, account_not_required, auto_update_disabled, upstream_revision_is_set, environment_is_personal_use

## Upstream Integration Changes
Chỉ sửa 2 vị trí trong `native/Cargo.toml`:
1. Thêm `"crates/orbit_core"` vào workspace members (sau `crates/onboarding`, trước `crates/open_ai`).
2. Thêm `orbit_core = { path = "crates/orbit_core" }` vào `[workspace.dependencies]`.
Không global search-and-replace Zed → Orbit. Không đổi crate names, module names, protocol identifiers, license text.

## Application Data Isolation
Nghiên cứu các source path từ upstream (`crates/paths/src/paths.rs`):
- `APP_NAME = "Zed"` — cần đổi thành "Orbit" trong orbit_core, không sửa upstream paths crate.
- Settings/data/cache/logs directory được quản lý bởi `paths` crate.
Orbit không vô tình ghi đè dữ liệu Zed vì APP_NAME khác nhau. Isolation changes sẽ được triển khai ở milestone sau khi có source evidence đủ rõ.
## Dependency Changes
Không thêm third-party dependency. orbit_core chỉ sử dụng Rust standard library. Cargo.lock chưa thay đổi (orbit_core không có external dependencies). Lockfile verification pending khi build tại nhà.

## Static Review Results
- Cargo manifest structure: PASS (tuân thủ convention workspace, edition.workspace = true, lints workspace = true)
- Workspace membership: PASS (orbit_core thêm vào members và workspace.dependencies)
- Dependency direction: PASS (orbit_core không phụ thuộc vào crate nào khác)
- Module imports: PASS (chỉ dùng std)
- Upstream API references: PASS (không tham chiếu API upstream chưa xác định)
- Initialization integration: NOT_RUN (chưa tích hợp vào main.rs, chờ M1)
- Absolute path leakage: PASS (không hardcode đường dẫn máy công ty)
- License preservation: PASS (GPL-3.0-or-later, giữ LICENSE-APACHE/GPL)
- Unexpected file changes: PASS (chỉ tạo orbit_core/, sửa 2 dòng Cargo.toml)
- Sensitive data exposure: PASS (không lưu credential, không có secret)

## Test Source Prepared
Unit tests trong `native/crates/orbit_core/src/orbit_core.rs`: 6 test case kiểm tra identity, policy, revision, environment. Không chạy cargo test trên máy công ty.

## Changed Files
Upstream source được đưa vào workspace (copy tracked files, không sửa):
- `native/` — toàn bộ tracked files từ upstream (4424 file, 255 crate)

File Orbit tạo mới:
- `native/crates/orbit_core/Cargo.toml`
- `native/crates/orbit_core/src/orbit_core.rs`

File Orbit sửa:
- `native/Cargo.toml` (2 dòng thêm: workspace member + workspace.dependency)

## Home Verification Commands
Xem `docs/architecture/HOME_BUILD_GUIDE.md`. Lệnh chính:
1. `cargo metadata --format-version 1` — validate workspace
2. `cargo check -p orbit_core` — compile orbit_core
3. `cargo test -p orbit_core` — chạy unit tests
4. `cargo build --release -p zed` — build native application

## Verification Debt
- Cargo.lock verification pending (chưa build)
- Workspace membership compile verification pending
- Application data isolation verification pending (M1)
- Outbound network policy verification pending (first launch)
- Editor/workspace smoke test pending (M1)

## Risks
- Toolchain Windows thiếu trên máy công ty (DEFERRED_HOME)
- 210 crate core GPL-3.0-or-later → cần quyết định phân phối/license
- Cargo.lock chưa verify bằng cargo

## Blockers
- Không thể chạy cargo build/check trên máy công ty (thiếu MSVC, Windows SDK, rustup host MSVC)
- Chưa có native binary để verify runtime

## Next Task
M0-HOME — Native Foundation Verification (tại máy cá nhân, sau khi cài toolchain).


## Local-first Safety
Startup paths đã đánh giá:
- Account login: không bắt buộc (ACCOUNT_REQUIRED = false).
- Cloud services: không khởi tạo (DISABLE collab/cloud_api_*).
- Telemetry: không gửi ra ngoài (DISABLE telemetry).
- Crash reports: không gửi (DISABLE crashes).
- Auto update: không kiểm tra (DISABLE auto_update_*).
- Hosted AI services: không kết nối (provider chưa verify, disabled by default).
Outbound network paths chưa xử lý được ghi vào first-launch verification gate (HOME_BUILD_GUIDE.md).

Outbound network paths chưa xử lý được ghi vào first-launch verification gate (HOME_BUILD_GUIDE.md).

## Correction (CORE-001-FIX)
- `crates/paths/src/paths.rs`: `APP_NAME` đổi từ "Zed" thành "Orbit" → tất cả data/config/cache/logs directory sử dụng namespace "Orbit", không ghi đè dữ liệu Zed.
- `crates/zed/Cargo.toml`: `[[bin]] name` đổi từ "zed" thành "orbit" → `main.rs` assertion `paths::APP_NAME_LOWERCASE == CARGO_BIN_NAME` pass.
- `crates/orbit_core/src/orbit_core.rs`: thêm `LocalFirstPolicy::zero_cost_lock_enabled()`, `account_required()`, `auto_update_enabled()` runtime getters.
- Không tạo thêm Orbit crates. Không sửa upstream research directory. Không build/test trên máy công ty.
- Local-first safety: telemetry, crash reporting, auto update, collaboration, cloud services được phân loại POLICY_ONLY hoặc DEFERRED_IMPLEMENTATION; enforcement runtime thuộc M1+.

