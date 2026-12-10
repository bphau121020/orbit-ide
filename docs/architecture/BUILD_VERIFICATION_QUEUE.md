# BUILD_VERIFICATION_QUEUE — ARCH-001

## M0-HOME-001 current result

| Item | Scope | Exact evidence | Result | Status |
| :--- | :--- | :--- | :--- | :--- |
| M0-HOME-001-SOURCE | `native/` | Lock SHA-256 `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`; four Orbit crates; pinned Zed revision verified | PASS | PASS |
| M0-HOME-001-RESOURCES | Home Windows host | OS/CPU/RAM/pagefile/GPU/volume/cache audit | 15.42 GiB RAM, 3.64 GiB free; C: 9.38 GiB free; D: 157.1 GiB free | PASS WITH RISK |
| M0-HOME-001-MSVC | VS Developer Command Prompt | `cl/link/lib/rc/mt` version/path probes | MSVC 14.44 + SDK 10.0.26100.0 operational | PASS |
| M0-HOME-001-PROBES | `.tmp/M0-HOME-001/probes/` | C/C++ compile-link, resource compile, Rust MSVC compile-link | All minimal probes PASS | PASS |
| M0-HOME-001-CMAKE | Pinned workspace | `native/docs/src/development/windows.md`; lock `cmake`/`aws-lc-sys` evidence | CMake absent | BLOCKED |
| M0-HOME-001-SPECTRE | Pinned Windows dependency set | VS installer component query and lock `msvc_spectre_libs` | Not verified/installed | BLOCKED |
| M0-HOME-001-RUST-MSVC | `1.100.0-x86_64-pc-windows-msvc` | Installed components/targets against `rust-toolchain.toml` | Base toolchain only; project components/targets missing | BLOCKED |
| M0-HOME-001-METADATA-MSVC | `native/` | `cargo +1.100.0-x86_64-pc-windows-msvc metadata --no-deps --locked` | Exit 0 | PASS |
| M0-HOME-001-DOMAIN-MSVC | Four Orbit crates | Targeted check/test/fmt/clippy | Not run before required prerequisites | NOT RUN |
| M0-HOME-001-OVERALL | Home native readiness | All required prerequisites + probes + MSVC domain verification | Required prerequisites incomplete | BLOCKED_PENDING_SYSTEM_PREREQUISITES |

## REBUILD-001 completed verification

| Item | Scope | Mục tiêu | Command | Result | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| REBUILD-001-PROVENANCE | Official Zed remote/tag | Verify `v1.31.0` exact commit | `git ls-remote --tags https://github.com/zed-industries/zed.git v1.31.0` | `d62d34e7670e83f6972ce583a54530bab66e8d9e` | PASS |
| REBUILD-001-METADATA | `native/` | Verify full workspace registration | `cargo metadata --format-version 1 --no-deps` | 265 members; `zed` + `orbit_agent` present | PASS |
| REBUILD-001-CHECK | `native/crates/orbit_agent/` | Compile recovery crate in full workspace | `cargo check -p orbit_agent --locked` | Exit 0, pinned 1.100.0 GNU | PASS |
| REBUILD-001-TEST | `native/crates/orbit_agent/tests/` | Recovery regression suite | `cargo test -p orbit_agent --locked` | 8 passed, 0 failed | PASS |
| REBUILD-001-FMT | `native/crates/orbit_agent/` | Targeted formatting | `cargo fmt -p orbit_agent -- --check` | Clean | PASS |
| REBUILD-001-CLIPPY | `native/crates/orbit_agent/` | Targeted lint | `cargo clippy -p orbit_agent --all-targets --locked` | Clean | PASS |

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
| AI-DOMAIN-CHECK | `native/crates/orbit_models/`, `native/Cargo.toml` | Verify historical AI domain implementation | `cargo check -p orbit_models` | Superseded by REBUILD-002-CHECK | Rust toolchain, orbit_core | CAO | SUPERSEDED_BY_REBUILD-002 |
| AI-DOMAIN-TEST | `native/crates/orbit_models/tests/` | Verify historical AI domain implementation | `cargo test -p orbit_models` | Superseded by REBUILD-002-TEST | Rust toolchain, orbit_core | CAO | SUPERSEDED_BY_REBUILD-002 |

## REBUILD-002 completed verification

| Item | Scope | Mục tiêu | Exact command | Result | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| REBUILD-002-METADATA | `native/` | Verify three Orbit domain/recovery members in reconstructed workspace | `cargo metadata --format-version 1 --no-deps --locked` | `orbit_core`, `orbit_models`, `orbit_agent` present | PASS |
| REBUILD-002-CHECK | `native/crates/orbit_core`, `native/crates/orbit_models`, `native/crates/orbit_agent` | Compile reconstructed domains and recovery crate | `cargo check -p orbit_core -p orbit_models -p orbit_agent --locked` | Exit 0, pinned 1.100.0 GNU | PASS |
| REBUILD-002-TEST | Orbit domain tests + recovery regression | Verify policy, registry, routing, usage, performance, quota, Observatory and recovery | `cargo test -p orbit_core -p orbit_models -p orbit_agent --locked` | 4 + 17 + 8 tests pass | PASS |
| REBUILD-002-FMT | Three targeted crates | Verify formatting | `cargo fmt -p orbit_core -p orbit_models -p orbit_agent -- --check` | Clean | PASS |
| REBUILD-002-CLIPPY | Three targeted crates | Verify lint | `cargo clippy -p orbit_core -p orbit_models -p orbit_agent --all-targets --locked` | Clean | PASS |
| REBUILD-002-RUNTIME | Provider/native app | Verify live provider and native application behavior | Provider API/native runtime | Not run by task scope | NOT_RUN |

## REBUILD-003 completed verification

| Item | Scope | Mục tiêu | Exact command | Result | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| REBUILD-003-METADATA | `native/` | Verify four Orbit domain/recovery members | `cargo metadata --format-version 1 --no-deps --locked` | `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent` present | PASS |
| REBUILD-003-CHECK | `native/crates/orbit_tasks/` and existing domain crates | Compile task engine plus existing domain crates | `cargo check -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked` | Exit 0, pinned 1.100.0 GNU | PASS |
| REBUILD-003-TEST | Task behavior and existing domain regressions | Verify lifecycle, dependencies, single slot, cancellation/reconciliation and regression safety | `cargo test -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked` | 4 + 17 + 14 + 8 tests pass | PASS |
| REBUILD-003-FMT | Four targeted crates | Verify formatting | `cargo fmt -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -- --check` | Clean | PASS |
| REBUILD-003-CLIPPY | Four targeted crates | Verify lint | `cargo clippy -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --all-targets --locked` | Clean | PASS |
| REBUILD-003-RUNTIME | Agent execution/native app | Verify actual execution and native runtime | Agent/provider/native runtime | Not run by task scope | NOT_RUN |

## REBUILD-004 completed verification

| Item | Scope | Mục tiêu | Exact command | Result | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| REBUILD-004-METADATA | `native/` | Verify four Orbit crates and local dependency graph | `cargo +1.100.0-x86_64-pc-windows-gnu metadata --format-version 1 --no-deps --locked` | Exit 0; four Orbit crates present | PASS |
| REBUILD-004-CHECK | Four Orbit crates | Compile integrated domain boundary | `cargo +1.100.0-x86_64-pc-windows-gnu check -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked` | Exit 0 | PASS |
| REBUILD-004-TEST | Four Orbit crates | Verify 43 baseline plus 28 cross-crate scenarios | `cargo +1.100.0-x86_64-pc-windows-gnu test -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked` | 71 behavioral tests pass; 0 failed/ignored | PASS |
| REBUILD-004-FMT | Four targeted crates | Verify formatting | `cargo +1.100.0-x86_64-pc-windows-gnu fmt -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -- --check` | Clean | PASS |
| REBUILD-004-CLIPPY | Four targeted crates | Verify lint | `cargo +1.100.0-x86_64-pc-windows-gnu clippy -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --all-targets --locked` | Clean | PASS |
| REBUILD-004-RUNTIME | Provider/native app | Verify provider and native runtime | Provider API/native runtime | Not run by task scope | NOT_RUN |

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
