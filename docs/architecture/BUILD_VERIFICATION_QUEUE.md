# BUILD_VERIFICATION_QUEUE — ARCH-001

## M0 recovery integrity gate

| Item | Scope | Mục tiêu | Command | Expected | Dependency | Priority | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| M0-RECOVERY-AUDIT | Git root, native inventory, known local sources | Xác minh provenance, missing foundation, backup và source preservation | Repository/filesystem audit | Evidence đầy đủ; không mất `orbit_agent` | Git + local filesystem | CAO | BLOCKED — SOURCE_UNAVAILABLE |
| M0-RECOVERY-METADATA | `native/` | Xác minh metadata workspace sau restoration | `cargo metadata --format-version 1 --no-deps` | Full workspace members và provenance đúng | Full native foundation | CAO | FAIL — MINIMAL ONLY |
| M0-RECOVERY-STANDALONE | `native/crates/orbit_agent/` | Kiểm tra recovery crate độc lập | `cargo check -p orbit_agent` và `cargo test -p orbit_agent` | 8 tests pass; không suy ra full integration | Minimal workspace | TRUNG BÌNH | PASS — STANDALONE ONLY |

## Recovery domain verification debt

| Item | Scope | Mục tiêu | Command | Expected | Dependency | Priority | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| RECOVERY-DOMAIN-CHECK | `native/crates/orbit_agent/`, `native/Cargo.toml` | Verify checkpoint, journal, failure và recovery source compile | `cargo check -p orbit_agent` | Không lỗi compile hoặc lint | Rust toolchain | CAO | DEFERRED_HOME |
| RECOVERY-DOMAIN-TEST | `native/crates/orbit_agent/tests/recovery_tests.rs` | Verify bounded recovery, reconciliation, cancellation và Zero Cost Lock invariants | `cargo test -p orbit_agent` | Tất cả synthetic tests pass | Rust toolchain | CAO | DEFERRED_HOME |

Hàng đợi kiểm thử build và runtime để Product Owner chạy batch tại máy cá nhân (DEFERRED_HOME). Mỗi mục cần chạy lệnh chính xác và ghi kết quả vào cột Status.

| Task ID | Source files | Required verification | Exact command | Expected result | Dependencies | Priority | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| ENV-001 | `crates/zed/src/main.rs`, `crates/zed/src/zed.rs` | Verify Zed v1.31.0 cargo check trên Windows | `cargo check -p zed --toolchain stable-x86_64-pc-windows-msvc` | Không lỗi compile | MSVC toolchain, Windows SDK, rustup host MSVC, long path | CAO | DEFERRED_HOME |
| ARCH-001-POC | `crates/gpui/`, `crates/editor/`, `crates/language_models/` | Verify GPUI + editor + language_models manifest hợp lệ | `cargo metadata --format-version 1` | JSON metadata không lỗi | Rust toolchain | CAO | DEFERRED_HOME |
| ARCH-001-BUILD | `crates/zed/` | Verify build release Zed trên Windows | `cargo build --release -p zed` | Binary `zed.exe` sinh ra | MSVC, Windows SDK, CMake, libwebrtc | CAO | DEFERRED_HOME |
| ARCH-001-NATIVE | Orbit source (sau ARCH-002) | Verify Orbit native build | `cargo build --release` | Binary Orbit sinh ra | Giống Zed | CAO | DEFERRED_HOME |
| UI-005-QA | `prototype/` | Re-run browser runtime audit | Playwright/Chrome DevTools MCP | DOM interaction, a11y tree verified | Playwright MCP, Chrome CDP | TRUNG BÌNH | DEFERRED_HOME |
| ARCH-001-RUNTIME | Native Orbit binary | Cold/warm startup, idle RAM/CPU, typing latency | Đo bằng công cụ sẵn có tại nhà | Số liệu thực, không giả định | Native binary | TRUNG BÌNH | DEFERRED_HOME |
| ARCH-002-ENV | `crates/zed/` | Verify Zed v1.31.0 cargo check trên máy nhà (baseline upstream) | `cargo check -p zed --toolchain stable-x86_64-pc-windows-msvc` | Không lỗi compile | MSVC, Windows SDK, rustup host MSVC, long path | CAO | DEFERRED_HOME |
| ARCH-002-CORE | `crates/orbit_*` (kế hoạch) | Verify Orbit fork compile | `cargo check --workspace` | Không lỗi compile | MSVC, Windows SDK, rustup host MSVC, long path | CAO | DEFERRED_HOME |
| ARCH-002-AI | `crates/orbit_ai/` (kế hoạch) | Verify AI Gateway mock compile & test | `cargo test -p orbit_ai` | Test pass | Rust toolchain, orbit deps | CAO | DEFERRED_HOME |
| ARCH-002-AGENT | `crates/orbit_agent/` (kế hoạch) | Verify Agent integration test | `cargo test -p orbit_agent` | Test pass | Rust toolchain, orbit deps | TRUNG BÌNH | DEFERRED_HOME |
| TASK-DOMAIN-CHECK | `native/crates/orbit_tasks/`, `native/Cargo.toml` | Verify orbit_tasks manifest và domain source compile | `cargo check -p orbit_tasks` | Không lỗi compile hoặc lint | Rust toolchain | CAO | DEFERRED_HOME |
| TASK-DOMAIN-TEST | `native/crates/orbit_tasks/tests/task_tests.rs` | Verify lifecycle, dependency graph, scheduler và execution safety | `cargo test -p orbit_tasks` | Tất cả synthetic tests pass | Rust toolchain | CAO | DEFERRED_HOME |
| ARCH-002-UI | `crates/orbit_ui/` (kế hoạch) | Verify UI verification debt (keyboard, focus, a11y, etc.) | Playwright/Chrome DevTools MCP | DOM interaction, a11y tree verified | Playwright MCP, Chrome CDP | TRUNG BÌNH | DEFERRED_HOME |
| ARCH-002-PERF | Native Orbit binary | Cold/warm startup, idle RAM/CPU, editor latency | Đo bằng công cụ sẵn có tại nhà | Số liệu thực, không giả định | Native binary | TRUNG BÌNH | DEFERRED_HOME |
| CORE-001-ENV | `native/Cargo.toml`, `native/rust-toolchain.toml` | Verify local fork workspace structure | `cargo metadata --format-version 1` | JSON metadata không lỗi, 256 members | MSVC, Windows SDK, rustup host MSVC, long path | CAO | DEFERRED_HOME |
| CORE-001-CORE | `native/crates/orbit_core/` | Verify orbit_core compile & test | `cargo check -p orbit_core && cargo test -p orbit_core` | Không lỗi compile, 6 test pass | Rust toolchain | CAO | DEFERRED_HOME |
| CORE-001-BUILD | `native/` | Verify upstream baseline build | `cargo build --release -p zed` | Binary sinh ra | MSVC, Windows SDK, CMake | CAO | DEFERRED_HOME |
| CORE-001-FIX-IDENTITY | `native/crates/paths/src/paths.rs`, `native/crates/zed/Cargo.toml` | Verify APP_NAME = "Orbit", bin name = "orbit", main.rs assertion | Static review + `cargo check -p orbit_core -p paths -p zed` | Không lỗi compile, assertion pass | Rust toolchain | CAO | DEFERRED_HOME |
| CORE-001-FIX-ISOLATION | `native/crates/paths/src/paths.rs` | Verify data directory namespace | First-launch check: `%APPDATA%\Orbit` created, `%APPDATA%\Zed` unchanged | Orbit namespace active | Native binary | TRUNG BÌNH | DEFERRED_HOME |
| CORE-001-FIX-NETWORK | `native/crates/telemetry/`, `native/crates/auto_update/`, `native/crates/crashes/` | Verify no outbound at first launch | First-launch network observation | Không kết nối outbound không mong muốn | Native binary | TRUNG BÌNH | DEFERRED_HOME |
| AI-DOMAIN-CHECK | `native/crates/orbit_models/`, `native/Cargo.toml` | Verify AI-DOMAIN-001, AI-RESEARCH-001 và AI-DOMAIN-002 compile | `cargo check -p orbit_models` | Không lỗi compile hoặc lint | Rust toolchain, orbit_core | CAO | DEFERRED_HOME |
| AI-DOMAIN-TEST | `native/crates/orbit_models/tests/` | Verify registry, routing, usage, performance, quota và safety regressions | `cargo test -p orbit_models` | Tất cả synthetic tests pass | Rust toolchain, orbit_core | CAO | DEFERRED_HOME |

## Orbit models verification debt bổ sung từ TASK-DOMAIN-001

- Xác minh TPS dùng token count và time interval nhất quán, đặc biệt first-to-last token semantics.
- Xác minh duplicate event sau khi event ID đã bị retention eviction.
- Xác minh usage summary semantics sau khi attempt history bị eviction.
- Xác minh global memory bounds của model/request/quota observation stores.
- Xác minh quota freshness được refresh ngay tại routing time, không chỉ khi caller nhớ gọi refresh trước đó.
- Xác minh partial/final usage reconciliation với sparse, duplicate, out-of-order và conflicting observations.
- Quota reservation chưa thuộc `orbit_models`; ghi nhận cho future AI Gateway integration, không coi local observation là reservation.

## Hướng dẫn chạy tại nhà

1. Cài Visual Studio Build Tools + Windows SDK ≥ 10.0.20348.
2. Cài Rust toolchain `stable-x86_64-pc-windows-msvc` và đặt làm default host.
3. Bật `LongPathsEnabled = 1` trong registry (yêu cầu administrator).
4. Mở `d:\projects\orbit_ide\native` (local fork workspace đã tạo trong CORE-001).
5. Chạy các lệnh theo hàng đợi trên, ghi kết quả vào cột Status.
6. Không chạy `cargo clean`, không tải toàn bộ dependency chỉ để chứng minh feasibility.
