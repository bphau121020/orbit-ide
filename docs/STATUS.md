# Orbit IDE — Current Status

## ORBIT-PRE-RELEASE-001 — 2026-12-14

- **Classification:** `MVP_PARTIAL`. Product-first development is verified for the scoped Skills/MCP and CLI integration; no release/package/installer/signing action was performed.
- **Runtime integration:** Skill roots now configure the shared `SkillRegistry`, explicit activation attaches untrusted skill context to the selected runtime session, MCP server registration/connect state is exposed through the same `RuntimeReadModel`, and CLI slash commands fail closed instead of becoming prompts. Live MCP/provider transport remains disabled by policy.
- **Native debug:** pinned Rust 1.100.0 MSVC `cargo build --offline --locked -j 1 -p zed --bin orbit` PASS, exit 0, duration 39m09s. Artifact `native/target/debug/orbit.exe`, 483,894,784 bytes, SHA-256 `cd4086bbbd30ca76bdfbddef3db43b3a3e6889de4b46929f360bec897a67ff34`; PE metadata `Zed Dev 1.31.0`.
- **Startup probe:** one launch with `--foreground --user-data-dir native/target/pre-release-disposable-profile`; window handle observed, profile namespace `Orbit-Editor-Stable` created, clean close returned exit 0. No existing Zed profile was touched and no executable remains running.
- **Verification:** consolidated pinned offline Orbit suite **169 passed, 0 failed**; Skills/MCP **23/23**; scoped `check`, Clippy `-D warnings`, fmt, `git diff --check`, CLI help and unsupported-slash probe PASS. `native/Cargo.lock` SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- **Remaining debt:** full `agent_ui` regression is not PASS: `message_editor::tests::test_context_completion_provider_mentions` exceeded 120 seconds and was stopped; native diff/diagnostics/review workflow, live provider/MCP matrix, full CLI approval/streaming/recovery matrix, and release build remain open. No OS sandbox or network isolation claim is made.

## SKILLS-MCP-001 + CLI-001 — 2026-12-14

- **Skills:** added the Orbit `SkillRegistry` over pinned `agent_skills` parsing. Configured absolute roots, one-level `SKILL.md` discovery, frontmatter validation, size bounds, revision identity, explicit activation, duplicate context identity, untrusted skill context, and activation budget are enforced. Scripts, downloads and permission escalation are not executed.
- **MCP:** added typed Orbit registry/state/tool-call boundary over pinned `context_server` protocol types. Server registration, explicit approval, stdio path/env validation, protocol capability/tool ingestion, schema-required input validation, server-scoped tool identity, bounded output and `OutcomeUnknown` non-replay are covered. Current local-first policy keeps MCP `Disabled`; no live server is auto-connected or launched, and remote HTTP remains unsupported.
- **CLI:** added standalone `orbit_cli` binary target using the existing `AgentRuntimeWorker`, `CliRuntimeClient` and `OrbitStore` profile. `--help`, `--version`, `chat`, `ask`, `plan`, `agent`, `queue`, `sessions`, `models`, `providers`, `status`, `skills` and `mcp` are backed or explicitly policy-labeled; no GUI/second backend/provider request is created.
- **Verification:** consolidated pinned offline suite **169 passed, 0 failed**; scoped registry fixtures **23/23**, `agent_ui` check, `orbit_agent`/`orbit_cli`/`agent_ui` Clippy `-D warnings`, fmt, CLI help/version PASS. Cargo.lock SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- **Remaining debt:** live MCP transport/approval persistence is intentionally blocked by policy and needs an approved local fixture; runtime skill activation/configuration is read-model scoped; CLI command approval/streaming/recovery integration and native diff/diagnostics remain incomplete. No release build or GUI launch.

## RECOVERY + COMMAND + NATIVE REVIEW — 2026-12-13

- **Recovery:** runtime ownership now uses a Windows kernel named mutex plus SQLite generation; active duplicate is rejected, fixture process exit permits generation-advancing reacquisition, and stale generations fail validation. Typed checkpoint payload v1 restores session/task/attempt/progress/dependencies references/actions/context budget/recovery state after close/reopen; invalid payloads and missing references fail closed. Unknown side effects remain unresolved and are never replayed.
- **Command:** `ExecuteUserCommand` is a separate explicit user-controlled path over the existing typed `CommandSpec` process runner: absolute executable/tool-root and workspace cwd, env-clear, secret-key rejection, no shell fallback, timeout and bounded output, permission plus durable journal. Autonomous Agent `ExecuteTool(ExecuteCommand)` remains unavailable without an OS sandbox; no OS sandbox claim is made.
- **Native review:** the existing GPUI Orbit Manage surface now consumes durable `RuntimeReadModel.changes` and presents changed files, origin and disposition. Unified diff, hunk navigation, accept/reject controls and file navigation are not connected to a verified native diff artifact; they remain unavailable rather than simulated.
- **Verification:** consolidated pinned offline Orbit regression **145 passed, 0 failed**; `orbit_agent` 37/37, `orbit_store` 7/7, native bridge 1/1; Clippy `-D warnings`, fmt, `cargo check --bin orbit` and scoped diff check PASS. Cargo.lock SHA-256 remains `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- **Remaining debt:** full native diff/review actions, autonomous containment, typed diagnostics integration, the bounded `agent_ui` management test that did not complete, and the prior `message_editor::tests::test_context_completion_provider_mentions` hang. No release build, executable launch, Windows configuration change, commit or push.

## STORE-002-FIX + REVIEW-002 — 2026-12-13

- **Pre-dispatch fix:** `AiGateway::dispatch` now allocates identities, calls the store authorizer transaction for request/network/reservation, commits `DispatchBoundaryEntered`, then calls `ProviderAdapter::start`; authorizer or boundary failure returns before transport. No exactly-once network claim is made.
- **Evidence:** provider fixture observed the committed boundary before `start`; injected durable-authorizer failure made **0 provider calls**. Unknown/failed post-boundary outcomes remain unresolved and are not replayed automatically.
- **Review:** durable change attribution and dispositions now survive close/reopen; existing native create/edit/patch evidence, revision checks, durable journal, accept/reject and safe undo remain scoped PASS. No duplicate diff engine or fabricated review surface was added.
- **Verification:** consolidated pinned offline Orbit regression **142 passed, 0 failed**; gateway tests 12/12, orbit_store 5/5, orbit_agent lib 35/35, GPUI bridge 1/1, protocol 1/1; Clippy, fmt, `cargo check --bin orbit`, diff check PASS. Cargo.lock remains SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- **Remaining blockers:** stale process-exit owner recovery with generation proof, full typed checkpoint payload restoration, native changed-files/unified-diff review UI, and the pre-existing `message_editor::tests::test_context_completion_provider_mentions` hang. No release build, launch or Windows configuration change.

## STORE-002 — 2026-12-13

- **Implemented:** `orbit_store` schema migration v2 adds first-class request, network-attempt, lifecycle, usage, checkpoint, change, recovery and runtime-ownership records. Existing databases migrate additively; corruption still fails closed and write operations use savepoints.
- **Runtime:** `AgentSessionDriver` now restores durable requests and review changes, records dispatch/lifecycle/usage/quota/checkpoint transitions, persists native change evidence and review dispositions, and marks unknown outcomes as recovery-required. Worker startup acquires a single runtime owner and shutdown releases it.
- **Verification:** consolidated pinned offline Orbit regression **141 passed, 0 failed**; `orbit_store` 5/5; `orbit_agent` lib 35/35 including request lifecycle close/reopen and worker ownership; GPUI native bridge 1/1 and protocol 1/1; Clippy, fmt, `cargo check --bin orbit`, diff check PASS. Cargo.lock remains SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- **Remaining blockers:** storage preflight occurs before gateway dispatch but request-id record commit follows provider start, so strict crash-atomic pre-network authorization is not yet complete; stale-owner process-exit recovery and full checkpoint payload restoration remain open. Full `agent_ui` remains unresolved at `test_context_completion_provider_mentions` (>60s). No release build or executable launch.

## EDITOR-BRIDGE-001-FIX — 2026-12-13

- **Fixed:** development asset resolution now selects the nested `native/` workspace when the repository contains both outer `.git` and `native/assets`; release embedding remains unchanged. The bridge also keeps a GPUI-owned channel sender so worker shutdown cannot wake the test scheduler from the runtime thread.
- **Verified:** native GPUI integration `1/1 PASS` covers read, edit/save, stale-revision conflict, patch/save and create-file through `Project`/`Worktree`/`Buffer`; asset resolver and embed probes `2/2 PASS`; coordinator protocol `1/1 PASS`.
- **Regression:** pinned offline Orbit crates `137 passed, 0 failed`; targeted Clippy `-D warnings`, fmt, `cargo check --bin orbit`, and scoped `git diff --check` PASS. `native/Cargo.lock` SHA-256 remains `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- **Remaining debt:** full `agent_ui --lib` is not PASS because `message_editor::tests::test_context_completion_provider_mentions` hung beyond 60 seconds; no bridge panic was observed after the keepalive fix. Unsupported rename/delete/list/search/command operations, STORE-002 durable records, runtime/first-launch and release verification remain open. No executable was launched.

## CORE-CLOSURE-001 — 2026-12-13

- **Dispatch/runtime safety:** gateway zero-cost/quota/reservation/cancellation/replay guards remain covered; Agent command execution is fail-closed without an OS-backed sandbox. Durable journal restore now reads persisted rows on restart, and a synthetic child exit `17` preserves `Started`/unresolved state without replay; no process or network sandbox claim is made.
- **Mutation/review safety:** runtime file mutation now requires the production native Zed buffer coordinator; durable intent, task-turn attribution, change evidence and safe undo remain enforced.
- **Persistence scope:** session/turn/task/journal/quota persistence remains available; request lifecycle, checkpoint, quota reservation and review disposition are not yet durable first-class records. Git/temp-fixture review coverage remains scoped and does not touch real credentials/remotes.
- **Verification:** consolidated pinned offline suite PASS: **137 tests**, 0 failed; `agent_ui` test binary lists 615 tests and focused Orbit management test PASS; fmt, Clippy (`-D warnings`) for five Orbit crates and `cargo check --bin orbit` PASS. Cargo.lock unchanged at SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- **Remaining blockers:** native buffer coordinator/Zed edit transaction, durable request/quota/checkpoint/review schema, full agent_ui runtime suite and native executable/runtime verification. No release build or executable launch was performed.

## MONOLITH-NATIVE-002 — Native Intelligence & Management Workspace — 2026-12-12

- **Implemented:** the existing native AgentPanel now has one in-panel `Manage` navigation surface with GPUI tabs for Model Intelligence, AI Observatory, Task Workspace, Provider Manager and Skills / MCP. Returning to Agent preserves the same workspace/panel and does not create a second shell.
- **Model state:** `OrbitManagementReadModel::from_registry` accepts a real `ModelRegistry` snapshot and an existing `RoutingDecision`; model identity, availability, access, cost, limits, capabilities, routing result, zero-cost eligibility and rejection count are rendered without duplicating routing logic. No registry snapshot is currently owned by the runtime, so the default view is explicitly unavailable.
- **Operations state:** Observatory consumes `ObservatorySnapshot`/`RequestLifecycle`, Tasks consumes `QueueReadModel` and task lifecycle labels, Providers enumerates exactly `ProviderId::ALL`, and Skills / MCP consumes optional `PermissionAudit` state. Empty/unavailable states remain explicit; no provider request, MCP process, credential or fake metric is created.
- **Verification:** pinned offline `agent_ui` check PASS; focused unit tests PASS 5/5 (2m23s); pinned offline Clippy `agent_ui` PASS (11.72s); pinned offline `zed --bin orbit` check PASS (16.35s); fmt and `git diff --check` PASS. No release build or executable launch.
- **Remaining debt:** runtime event bridge/store ownership, live navigation verification, registry/task/gateway subscriptions, real provider configuration/adapter state, first-launch safety and visual/runtime acceptance remain deferred.

## MONOLITH-NATIVE-001 — Native Agentic Workspace — 2026-12-12

- **Implemented:** reused the native Zed/GPUI `AgentPanel` as the Orbit Agent Workspace surface and added a compact native Orbit workspace bar with interactive `Ask`, `Agent`, `Plan` and `Queue` modes.
- **Orbit integration:** added a typed read model sourced from `LocalFirstPolicy` and carrying `QueueReadModel`, `RequestLifecycle` and `RecoverySafetyState` boundaries. Unwired runtime stores render as unavailable/not connected; no provider response or synthetic task/model data is generated.
- **Safety:** hosted AI and background execution remain disabled by the existing local-first policy. Existing editor, workspace, terminal, project, Git, LSP, settings and command-palette ownership remains with pinned Zed/GPUI; no duplicate editor or prototype HTML renderer was added.
- **Verification:** pinned Rust 1.100.0 MSVC `fmt -p agent_ui -- --check`, offline locked `check -j 1 -p agent_ui` (exit 0), offline locked Clippy `-p agent_ui` (exit 0, 3m38s), offline locked `check -j 1 -p zed --bin orbit` (exit 0, 22.72s) and `git diff --check` PASS. Existing 109-test evidence is reused; no release build or executable launch.
- **Integrity:** `native/Cargo.lock` changed only for the required internal Orbit dependency edges; current SHA-256 `fedd261e29cbc1b8342ec310d73354bff45a3882940999cbce0e64fe5ea68b77`.
- **Remaining debt:** route-level Monolith views, runtime event bridge/store wiring, real session/task/model lifecycle, first-launch acceptance and symlink privilege probe remain deferred. Native release remains `DEFERRED_MILESTONE`.

## CORE-002-NATIVE — Product-first development directive — 2026-12-12

- Product Owner has stopped Windows resource optimization work. `PRODUCT_FIRST_DEVELOPMENT` and `WINDOWS_UNTOUCHED` are now authoritative for native implementation.
- Orbit development may proceed with targeted source integration, check, tests, fmt and Clippy. Production release compilation is `DEFERRED_MILESTONE`; the prior LLVM ThinLTO allocation failure remains verification debt, not an unrelated implementation blocker.
- No pagefile, registry, service, RAM, security or other Windows configuration changes are authorized. Existing 109-test, fmt, Clippy, Startup Safety and release-artifact evidence remains preserved.

## CORE-002-NATIVE implementation — 2026-12-12

- **Implemented:** native window system-tab grouping now uses the Orbit identity (`orbit`) through `paths::APP_NAME_LOWERCASE`, matching the Orbit app ID/profile namespace and preventing Zed/Orbit tab-group collisions.
- **Inherited from pinned Zed/GPUI:** local file/folder open, workspace/project/worktree management, Explorer CRUD surfaces, buffers/tabs/splits, dirty/save/undo/redo, clipboard/input, Quick Open/Command Palette, search/replace, syntax/highlighting/folding/diagnostics, terminal, local Git, installed LSP, settings and themes. Source presence is classified `INHERIT`, not runtime PASS.
- **Adapted and preserved:** Orbit package/binary identity, profile/data paths, startup safety gates, local-first policy and system window identity. Monolith v2.0 native shell/read-model/event bridge remains `ADAPT/IMPLEMENT` work.
- **Verification:** `cargo fmt -p zed -- --check`, pinned offline `cargo check --locked -j 1 -p zed --bin orbit` (exit 0, 5m21s) and pinned offline Clippy for `zed --bin orbit` (exit 0, 10.28s) PASS; existing 109 tests are reused unchanged. No release build or executable launch.
- **Remaining debt:** native runtime acceptance for real filesystem/editor/LSP/Git/terminal flows, Orbit Agent/event bridge, first-launch safety and symlink privilege probe remain deferred; production release remains `DEFERRED_MILESTONE`.

## M0-HOME-003-FINAL-BUILD — Gate 1 recheck — 2026-12-12

**Status:** `BLOCKED_RESOURCE`; stopped before integrity/build gates as required.

- Current RAM: 15.42 GiB total, 5.50 GiB available (previous 3.36 GiB); improved but below the provisional 8 GiB target.
- Current commit: 12.59/24.92 GiB, headroom 12.33 GiB (previous 3.53 GiB); improved but below the provisional 24 GiB target.
- Pagefile: `C:\pagefile.sys`, 9,728 MiB allocated, 16 MiB current/peak usage; `AutomaticManagedPagefile=False`; WMI/registry report `InitialSize=0`, `MaximumSize=0`, so no finite configured maximum was confirmed.
- C: 81.20 GiB free and D: 121.85 GiB free, both above provisional disk targets. WSL `docker-desktop` is stopped and no `vmmemWSL` process was observed.
- Native build was not started because the memory/commit gates remain insufficient after the prior LLVM allocation failure. No source/Cargo.lock changes were made by this recheck.

## M0-HOME-003-RESOURCE-RECHECK — 2026-12-12

**Status:** `BLOCKED_RESOURCE`; read-only recheck only, no tests/build/launch performed.

- Latest sample: 15.42 GiB physical RAM, 3.36 GiB available; committed 24.21/27.74 GiB, headroom 3.53 GiB. RAM fluctuated between 3.36 and 3.95 GiB during the read-only sampling window.
- Pagefile: `C:\pagefile.sys`, 12,614 MiB allocated, 2,287 MiB current usage, 3,899 MiB peak; Windows automatic management is enabled and no fixed maximum is exposed (`?:\pagefile.sys`).
- Disk: C: 80.97 GiB free (previous 6.56, +74.41); D: 121.87 GiB free (previous 127.8, -5.93). Cargo target remains D: `native/target` 37.18 GiB; registry 1.83 GiB; Cargo git 0.66 GiB; TEMP 4.45 GiB on C:.
- WSL/Docker: `vmmemWSL` is running at about 5.4 GiB private and 1.37 GiB working set; Docker Desktop WSL distribution is running. No process was terminated or reconfigured.
- Build decision: C:/D: pass provisional disk targets, but RAM and commit headroom are far below 8/24 GiB and prior LLVM allocation failure makes retry unsafe. Wait for Owner approval and a lower-pressure measurement.

## M0-HOME-003-SAFETY-CLOSURE — 2026-12-12

**Status:** `PARTIAL / BLOCKED_RESOURCE`; startup safety slice is verified without launching `zed.exe` or `orbit.exe`.

- Resources: 15.42 GiB RAM total, 4.41 GiB free; commit 25.99/29.79 GiB; pagefile C: 12,614 MiB allocated, 2,730 MiB used; C: 6.56 GiB free, D: 127.8 GiB free; `native/target` 37.18 GiB, Cargo registry 1.83 GiB, Cargo git 0.66 GiB, TEMP 4.42 GiB. `vmmemWSL` is the largest observed process at about 1.33 GiB working set.
- Subprocess/extension/LSP: automatic restore, agent/extension process execution, extension install/update and automatic LSP start are gated; no OS process/network sandbox is claimed. Explicit user terminal and explicitly requested local LSP remain separate runtime paths.
- Git: application remote push/pull/fetch and GitClone are fail-closed; synthetic repository `status` passed with a mock credential helper and no remote operation. Actual repo remote is SSH GitHub; Git credential helper configuration was inspected but no credential or remote access was performed.
- Paths/IPC: traversal, relative, alias, case-insensitive collision and Zed-root collision tests pass; synthetic junction is a Windows `ReparsePoint` and is rejected by validation; symlink probe is `BLOCKED` because Administrator privilege is unavailable. Synthetic Orbit mutex/named-pipe namespaces are distinct and have no Zed fallback; CLI/runtime E2E remains deferred.
- Verification: 109 regression tests PASS, fmt PASS, targeted Clippy for affected crates and `zed --bin orbit` PASS; Cargo.lock SHA-256 `2cdd350c807a6e20cf813427bdd028e958adbf5d5c017aeb4a762fa8c44071d8`, `git diff --check` PASS.
- Native release remains blocked by prior LLVM allocation failure and current commit/RAM headroom. Recommended next command after Owner resource approval: `cargo +1.100.0-x86_64-pc-windows-msvc --config .cargo/bundle-config.toml build --release --package zed --bin orbit --target x86_64-pc-windows-msvc --locked -j 1`.

## M0-HOME-003-RESOURCE-FIX — 2026-12-12

**BLOCKED_RESOURCE / BLOCKED_FIRST_LAUNCH**. Chưa chạy lại release. Không có orbit.exe. SHA-256 zed.exe vẫn khớp baseline M0-HOME-002. Runtime M0-HOME-004 chưa xác minh.

- Ban đầu RAM trống 4,52/15,42 GiB, commit 22,18/24,87 GiB. Pagefile C tự quản lý, Windows không báo mức tối đa cố định. Phân bổ tăng từ 9.671 lên 11.733 MiB, dùng 2.070 MiB ở mẫu sau, đỉnh ghi nhận 3.899 MiB. Khi check, commit 24,80/26,88 GiB, RAM trống 3.501 MiB. C còn 5,00 GiB, D còn 128,54 GiB. vmmemWSL ban đầu có 5,35 GiB private bytes. TEMP/TMP thuộc LocalAppData trên C, cache native/target trên D.
- Lần trước rustc báo LLVM allocation failed trong codegen với thin LTO. Mã 0xc0000409 riêng lẻ không đủ để kết luận nguyên nhân. Chưa có bằng chứng lỗi linker. Ngưỡng và lệnh chờ trong BUILD_VERIFICATION_QUEUE.
- Đã kiểm tra fmt, check orbit và CLI, 109 test PASS. Lockfile thay đổi 7 tham chiếu đến crate có sẵn so với đầu task, hash ở SOURCE_INVENTORY. ConPTY debug đúng đích, bản release cũ chỉ có tệp trong release/build.
- Chưa chứng minh chặn mọi subprocess, LSP explicit, Git helper, provider riêng, junction và IPC giả mạo. Tạm ngừng tự restore, tự nạp extension và LSP để giảm rủi ro. Cần kiểm thử hoạt động cục bộ và các trường hợp settings/CLI/approval trong VERIFICATION_DEBT trước first launch.

## M0-HOME-003 — Orbit Identity & Startup Safety — 2026-12-12

- **Status:** `PARTIAL / BLOCKED_NATIVE_RELEASE_RESOURCE`; source safety slice is implemented, native release artifact is not produced.
- **Identity/isolation:** package `zed` is preserved for upstream compatibility; application binary is `orbit.exe`; release IDs/names, URL/IPC schemes, credential namespace and default data paths are Orbit-scoped. Custom data paths reject relative/traversal/reparse paths and lexical/canonical collision with Zed roots.
- **Startup policy:** account/cloud/collaboration/remote/hosted-AI/web-search/telemetry upload/auto-update/implicit-download defaults are disabled; startup installs `BlockedHttpClient`; extension auto-install/update and dev-container startup are gated. No executable was launched.
- **Verification:** pinned Rust 1.100.0 MSVC; fmt/check/clippy PASS; targeted safety tests 9 PASS; existing four-crate domain suite PASS (99 existing tests plus 1 new safety test, 100 reported); `git diff --check` PASS.
- **ConPTY:** official Microsoft package was present; Windows PowerShell `Expand-Archive` failed on the local .NET overload, so the build script now extracts the same package with `tar`; `conpty.dll` and `OpenConsole.exe` were copied into the debug target.
- **Native build:** exact release command with bundle config, package `zed`, binary `orbit`, x64 and `--locked -j 1` reached final `zed` compilation but failed with LLVM `out of memory / Allocation failed`, process status `0xc0000409`; `orbit.exe` absent. Existing `zed.exe` remains unchanged: SHA-256 `d715c6230f5bd51a0c5a28de31f4522ef1f6d42681b8f1cbc707e3f3a84a4cc1`.
- **Integrity/resources:** Cargo.lock changed only by 7 internal dependency edges; current SHA-256 `33640acbf703f00810a1f4528764aaa8882393e2031caf761f8c0dd3ff53677e`; D: had ~142.6 GB free, but RAM/pagefile headroom fell below 1 GB during LLVM. Rebuild is blocked until a resource-safe owner-approved configuration is selected; first launch remains blocked.

## M0-HOME-002 — Native Baseline Build — 2026-12-12

- **Gate 1:** `PASS`; x64 DevCmd/MSVC 14.44.35207, matching Spectre payload, strict `msvc_spectre_libs` 0.1.3 fixture, C++ `/Qspectre /MT` link và CMake/Ninja fixture đều PASS.
- **Build:** `PASS`; exact pinned command completed with exit code `0`, release profile, package `zed`, target `x86_64-pc-windows-msvc`, `-j 1`, duration `159m 16s`.
- **Artifact:** `native/target/x86_64-pc-windows-msvc/release/zed.exe`, `269,972,480` bytes; SHA-256 `d715c6230f5bd51a0c5a28de31f4522ef1f6d42681b8f1cbc707e3f3a84a4cc1`; PE x64, Windows GUI, entry point `mainCRTStartup`; chưa launch.
- **Integrity/resources:** Cargo.lock SHA-256 vẫn `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`; source/lock diff check PASS; sau build còn ~7.8 GiB RAM, D: ~146.77 GiB, pagefile allocated ~11.0 GiB.
- **Remaining risk:** build warning cho biết `conpty.dll` và `OpenConsole.exe` không được copy vào output; cần xác minh packaging/startup ở M0-HOME-003 trước first launch. Không coi warning này là lý do để bypass safety checks.
- **Next gate:** M0-HOME-003 — Orbit Identity & Startup Safety; không chạy `zed.exe` trong task này.

## M0-HOME-001-SPECTRE-FIX — 2026-12-12

- **Status:** `BLOCKED_OWNER_UAC`.
- **Root cause:** x64 DevCmd discovery đúng (`VCToolsVersion=14.44.35207`), nhưng `lib\spectre\x64` không tồn tại; generic `VC.Runtimes.x86.x64.Spectre` metadata không đủ cho toolset 14.44.
- **Required fix:** install exact official component `Microsoft.VisualStudio.Component.VC.14.44.17.14.x86.x64.Spectre`; non-elevated setup attempt returned exit 1.
- **Evidence:** CMake/Ninja fixture PASS; strict `msvc_spectre_libs` 0.1.3 fixture FAIL với “No spectre-mitigated libs were found”.
- **Next build remains gated:** after Spectre fixture PASS, run M0-HOME-002 with pinned `zed` release command and one Cargo job; do not start now.

## M0-HOME-001-FINAL — 2026-12-12

- **Status:** `PARTIAL / BLOCKED_SPECTRE_RUNTIME`.
- CMake 3.31.6-msvc6, Ninja 1.12.1, MSVC 19.44.35230, linker 14.44.35230.0, RC 10.0.10011.16384 và MT hoạt động trong x64 Developer Command Prompt.
- CMake Ninja fixture configure/build PASS trên D:. `vswhere` nhận CMake Project và Spectre component, nhưng filesystem thiếu `VC\Tools\MSVC\14.44.35207\lib\spectre\x64`.
- `msvc_spectre_libs` 0.1.3 fixture với feature `error` FAIL đúng tại missing Spectre libraries; native readiness chưa được đánh dấu PASS.
- Source/Cargo.lock integrity PASS; lock SHA-256 vẫn `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`.
- Resource snapshot: ~3.15 GiB RAM free, C: ~12.8 GiB free, D: ~157.0 GiB free; đề xuất M0-HOME-002 khởi đầu `-j 1`.
- **Proposed M0-HOME-002:** `cargo +1.100.0-x86_64-pc-windows-msvc --config .cargo/bundle-config.toml build --release --package zed --target x86_64-pc-windows-msvc --locked -j 1`; expected artifact `native/target/x86_64-pc-windows-msvc/release/zed.exe`.

## HOME-MODE-001 — 2026-12-12

- **Mode:** `HOME_MODE` đã được Product Owner xác nhận trên máy cá nhân.
- **Source reconciliation:** `PASS`; bốn Orbit crates, scoped modules/tests và `native/Cargo.lock` khớp handoff; lock SHA-256 giữ nguyên `e692c8a4c80bef549bb35bc8280843297b7e20389ea3756236f37c6f51fc0868`.
- **Toolchain:** Rust 1.100.0 MSVC components/targets, VS Developer Command Prompt, C/C++/SDK/resource/Rust probes `PASS`; metadata và fmt check `PASS`.
- **MSVC domain verification:** `PASS`; check, test và clippy cho `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent`; 99 tests pass, 0 fail/ignored; doc-tests 0.
- **Scoped fixes:** bỏ `const` không hợp lệ trong `ContextSession::history_len`, thay `Option::map` side-effect bằng `if let`, bỏ redundant clone; fmt đã sạch.
- **Remaining blocker:** CMake và Spectre libraries chưa được VS Installer bổ sung; lệnh installer không thành công do yêu cầu quyền/UAC. Full native application build/launch chưa chạy.
- **Next owner action:** chạy VS Installer elevated để thêm `Microsoft.VisualStudio.Component.VC.CMake.Project` và `Microsoft.VisualStudio.Component.VC.Runtimes.x86.x64.Spectre`, sau đó rerun native readiness gate.

## AGENT-INTEGRATION-DESIGN-001 — 2026-12-11

- **Status:** `DESIGN_ONLY` — cập nhật end-to-end Agent lifecycle trong `docs/architecture/AGENT_RUNTIME_SPEC.md` dựa trên scheduler, coordinator, gateway, context, permissions, recovery và persistence evidence hiện hữu.
- **Coverage:** identities/ownership, context→routing→quota→dispatch→stream/tool→completion, approval/quota/cancellation/reconciliation, failover, restart/single-active-task, transaction boundaries, bounded ownership và GPUI/background split.
- **HOME_MODE scenarios:** 10 acceptance scenarios đã định nghĩa; chưa chạy runtime/compile/test.
- **Blockers:** thiếu `AgentSessionDriver`, durable store adapter, tool executor, GPUI event bridge, context-to-provider loop và approval restart generation; ToolPermissionEngine chưa được gateway/dispatch gọi.

## DOMAIN-REVIEW-001-FIX — 2026-12-11

- **P0:** `PARTIAL` — mandatory context vượt category quota được phép dùng global budget; global overflow vẫn trả typed error; optimized estimated/verified usage được đồng bộ.
- **P1:** `PARTIAL` — gateway kiểm tra duplicate/capacity, reserve request/quota trước provider start; `Rejected` cleanup an toàn, `Transport` giữ `OutcomeUnknown`.
- **P2:** `PARTIAL` — thêm capacity limits cho request/reservation/event tracking và không eviction state đang active/unknown.
- **Verification:** static review only; targeted regression tests đã chuẩn bị nhưng chưa chạy Cargo/Rust, không đóng verification debt.
- **Deferred debt:** ToolPermissionEngine dispatch integration, approval invalidation, durable reservations và actual execution-boundary enforcement vẫn `DEFERRED_HOME`.

## DOMAIN-REVIEW-001 — 2026-12-11

- **Status:** `PARTIAL` — targeted static integration review completed for the four Orbit domain crates; production source was not modified.
- **High confirmed:** `context::ContextAssembler::optimize` subtracts required tokens from a smaller category quota and can return `ArithmeticOverflow`; `optimization_preserves_mandatory_context_and_tracks_savings` is pending execution.
- **High integration debt:** `ToolPermissionEngine::revalidate` has no call site in coordinator/gateway/dispatch; approval invalidation and execution-boundary enforcement remain unintegrated.
- **Medium risks:** gateway provider start precedes in-memory reservation insertion; request/reservation/event maps have no capacities; context usage fields are not fully synchronized after optimization.
- **HOME_MODE blocker:** no Cargo compilation/test execution; source compatibility and remaining integration boundaries are unverified.

## STORE-DESIGN-001 — 2026-12-11

- **Status:** `DESIGN_ONLY` — cập nhật authoritative addendum trong `docs/architecture/PERSISTENCE_SECURITY.md` cho ownership, schema tối thiểu, migrations, transaction ordering, restart recovery, retention và credential isolation.
- **Evidence:** đã inspect local `db`/`sqlez` connection, savepoint, migration và write-queue APIs; lựa chọn hiện tại là thin `orbit_store` adapter trên nền này, chưa có Orbit schema/API implementation.
- **Safety:** durable tool intent trước side effect; `Started`/`OutcomeUnknown` không replay; unresolved quota reservation giữ nguyên; active approvals invalidated sau restart; corruption fail-closed.
- **Deferred:** serialization, orbit_store, migrations, crash/corruption harness, archive worker, credential adapter, scheduler restore integration và native HOME_MODE acceptance tests.

## TOOL-DOMAIN-001 — 2026-12-11

- **Implementation:** `PARTIAL` — thêm pure `orbit_agent::tool_permissions` engine với typed tool actions, Allow/RequireApproval/Deny và typed reasons.
- **Safety:** deny-by-default cho unknown/missing evidence; permission scope theo task/workspace/kind; approval bind task/attempt/action/target/expiry và single-use; LocalFirstPolicy, cancellation, unresolved outcome và untrusted content không bị vượt qua.
- **Boundaries:** không thực thi tool, filesystem, terminal, MCP, OS sandbox hoặc network; actual Windows path validation/execution-boundary enforcement là `DEFERRED_HOME`.
- **Tests prepared:** default deny, scoped permissions, approval lifecycle/replay/expiry/mismatch, cancellation, task mismatch, policy precedence, untrusted content, capacity và bounded audit.
- **Verification:** static source review only; Cargo compilation/tests chưa chạy theo OFFICE_MODE.

## TOKEN-DOMAIN-001 — 2026-12-11

- **Implementation:** `PARTIAL` — mở rộng `orbit_agent::context` với category budget theo model, deterministic optimization, bounded session history, revision-aware reusable references và incremental recording.
- **Preservation:** mandatory instructions/task context và unresolved tool outcomes vẫn bị ép `Required`; trust/provenance giữ nguyên; optional duplicate/stale/unavailable references không được tái sử dụng.
- **Accounting:** theo dõi original/optimized estimated tokens, estimated savings và provider-reported usage độc lập; không giả định prompt caching hoặc cross-model reuse.
- **Tests prepared:** duplicate/unchanged context, revision change, stale/unavailable reference, small window, mandatory preservation, model failover, overflow/invalid estimate, zero/capacity boundary, savings và deterministic ordering.
- **Verification:** static source review only; Cargo compilation/tests chưa chạy theo OFFICE_MODE và được ghi trong verification debt.

## UI-005-QA — 2026-12-10

- **Mode:** `OFFICE_MODE`; local prototype served on `127.0.0.1` and stopped after verification.
- **Status:** `PARTIAL` — implementation fix complete; browser reload verification remains deferred.
- **Prototype:** `prototype/index.html` and static JS/CSS loaded successfully through Playwright MCP.
- **Coverage:** 9 routes + Command Palette + Notification Center overlay; workspace/agent/model/task/notification/orb/palette scenarios exercised.
- **Viewports:** 1280×720, 1440×900 và 1920×1080; no horizontal body overflow observed.
- **Accessibility:** accessibility snapshots, keyboard focus traversal, dialog focus restoration and accessible-name checks exercised.
- **Localization/reduced motion:** EN/VI switching and `data-reduced-motion=true` verified.
- **Console:** 0 errors, 0 warnings reported by Playwright console inspection.

## UI fix — 2026-12-10

- Agent Session close controls, safe notification viewport bounds và two-row timeline step layout đã được sửa; đã verify tại 1280×720, 1440×900 và 1920×1080.

## UI-005-QA-FIX — 2026-12-10

- **Implementation:** `PASS` — `agentPromptDraft` có default rỗng và được khôi phục có kiểm tra kiểu từ LocalStorage.
- **Root cause:** `loadState()` bỏ qua `layout.agentPromptDraft` dù `persist()` đã ghi toàn bộ layout.
- **Offline verification:** `PASS` — Node VM regression và `node --check` cho 9 prototype JS files.
- **Browser verification:** `DEFERRED_HOME` — implementation/static fix đã hoàn tất; chỉ browser reload verification còn chờ Owner confirmation cho localhost/Playwright.
- **Navigation coverage:** approved design có 9 routes; Command Palette và Notification Center là overlays, không phải route thứ 10.
- Các fix close Agent Session, notification bounds và two-row timeline được giữ nguyên.

## UI viewport fix — 2026-12-10

- **Implementation/static:** `PASS` — app shell dùng `100vh` fallback + `100dvh`; bottom panel bị giới hạn theo viewport, giữ header và cuộn content nội bộ.
- **Browser verification:** `DEFERRED_HOME` — chưa có Owner confirmation cho localhost/Playwright trong OFFICE_MODE.

## NATIVE-SAFETY-AUDIT-001 - 2026-12-10

- **Status:** `PARTIAL` - static audit completed; runtime network isolation and native startup remain `UNVERIFIED`.
- **Startup:** `native/crates/zed/src/main.rs::main` initializes DB, single-instance IPC, crash handler, HTTP client, `Client::production`, telemetry, auto-update, extensions, then authentication and workspace restore.
- **Safety gaps:** upstream Zed identity remains in `paths::APP_NAME`, Windows `app_identifier`, bundle identifiers, IPC mutex/pipe names and credential defaults; no Orbit-specific isolation enforcement is present in inspected source.
- **Outbound risks:** auto-update polling, telemetry flush, crash sidecar, extension auto-install/update, hosted AI/search and cloud/collab paths are initialized or reachable; no runtime traffic test was run.
- **Scope preserved:** local editor, project, terminal, Git and LSP initialization paths were not changed.

## NATIVE-SAFETY-DESIGN-001-FIX - 2026-12-10

- **Status:** `DESIGN_APPROVED` — this FIX section is authoritative over conflicting earlier design statements in `PERSISTENCE_SECURITY.md`.
- **Next execution mode:** `WAITING_FOR_HOME_MODE`.
- Specification corrected: Cargo package `zed` is preserved; only executable/app/namespace isolation is changed in the future implementation.
- Orbit v1 upstream account/cloud/collab/remote/hosted-AI/upload/update capabilities are disabled by design; local editor and installed tooling remain enabled.
- HTTP gating is defense-in-depth only; WebSocket, SSH, subprocess, Git remote, extension/LSP and MCP boundaries remain HOME_MODE verification debt.
- No production source, build, network or runtime verification was performed.

## GATEWAY-DOMAIN-001 - 2026-12-10

- **Implementation:** source prepared in `native/crates/orbit_agent/src/gateway.rs`; no transport, endpoint or credential implementation.
- Reuses `DomainCoordinator`, `ModelRegistry::route`, `orbit_core::LocalFirstPolicy`, existing scheduler/recovery and six approved `ProviderId` values.
- Adds provider adapter contract, opaque request payload, request/attempt/network identity, stream lifecycle events, stale/duplicate rejection and cancellation handling.
- Adds dispatch-time routing revalidation, reservation ledger with `OutcomeUnknown`, reconciliation, and usage/performance delegation to `orbit_models`.
- Synthetic mock-provider regression tests prepared in `native/crates/orbit_agent/tests/gateway_tests.rs`.
- **Verification:** static source checks only; Cargo/Rust tests and compilation are `DEFERRED_HOME`.
- **Blockers/debt:** no runtime transport, provider contract or full native build verification; Cargo.lock unchanged.

## CONTEXT-DOMAIN-001 - 2026-12-10

- **Implementation:** source prepared in `native/crates/orbit_agent/src/context.rs`; no tokenizer, filesystem scan, summarizer or network path.
- Reuses `ContextHandoff`, `FileReference`, `ToolOutcomeSummary` and existing checkpoint/recovery types; gateway/routing/recovery behavior unchanged.
- Adds typed task/instruction/file/diagnostic/tool/summary/checkpoint payloads, provenance/revision-aware dedupe, deterministic required/priority/relevance ordering and trust classification.
- Adds checked context-window budgeting with reserved output/safety margin, estimated versus verified token accounting, bounded item/payload sizes and typed insufficient-budget errors.
- Mandatory objectives/instructions and unresolved tool outcomes cannot be silently omitted; file/tool data is classified as untrusted data.
- Synthetic regression tests prepared in `native/crates/orbit_agent/tests/context_tests.rs`, including handoff reconstruction for smaller replacement contexts.
- **Verification:** static source checks only; Cargo/Rust tests and compilation are `DEFERRED_HOME`.

## NATIVE-UI-MAPPING-001 — 2026-12-11

- **Status:** `DESIGN_ONLY` — mapping 9 route, 2 overlay, 4 workspace mode và CORE-002 order sang GPUI native bằng local prototype, frozen design và pinned Zed symbols.
- **Reuse boundary:** giữ editor/terminal/project/Git/LSP; reuse/adapt `Workspace`, dock/panel, `CommandPalette`, `Notifications`, `Editor`, `TerminalView`, `AgentPanel`, GPUI focus/keymap.
- **Orbit components:** Model Intelligence, Observatory, Task Board, Provider Manager, Skills/MCP, Orb, mode picker và read-model/event bridge được map trong `docs/design/NATIVE_HANDOFF.md`.
- **Blockers:** thiếu native route/read-model adapter, GPUI event bridge, durable UI-state adapter và restart approval generation; chưa compile/runtime verify trong OFFICE_MODE.

## HOME-HANDOFF-001 — 2026-12-11

- **Readiness:** `READY_FOR_OWNER_RECONCILIATION_ONLY` — targeted inventory xác nhận workspace, bốn Orbit crates, modules/tests và specifications hiện hữu; chưa đủ bằng chứng để chạy HOME_MODE.
- **Integrity:** `native/Cargo.lock` SHA-256 hiện tại `E692C8A4C80BEF549BB35BC8280843297B7E20389EA3756236F37C6F51FC0868`; manifest/source/test hashes và provenance được ghi trong `SOURCE_INVENTORY.md`.
- **Boundary:** không transfer/upload/archive/synchronize; `native/target` và `.tmp` là generated/local material; không phát hiện credential/raw secret trong scoped Orbit source, nhưng credential isolation vẫn phải kiểm tra tại HOME_MODE.
- **Order:** source integrity/reconciliation → M0-HOME-001-FIX → domain compile/regression → prototype browser QA → M0-HOME-002 baseline → M0-HOME-003 startup safety → M0-HOME-004 isolated first launch → CORE-002/Agent Integration.
- **Blockers:** không chạy Cargo/Rust/network/localhost/Git; provenance là upstream Zed + reconstructed Orbit, không khẳng định identical historical fork; verification debt chưa đóng.

## UI-007 — 2026-12-11

- **Status:** `PARTIAL` — prototype chuyển Agent panel sang conversation-first với Ask/Agent/Plan/Queue, Agent mặc định, persistent session history, synthetic tool activity và change review.
- **Review:** changed-files card hiển thị additions/deletions, origin Agent/user, inline diff, Review Changes, scoped Undo, local Git/history và remote state; không imply commit/push.
- **CLI design:** IDE và standalone CLI dùng chung Agent Runtime/session store/ToolPermissionEngine/SequentialScheduler; command contract đã ghi trong `AGENT_RUNTIME_SPEC.md`; chưa implement Rust.
- **Verification:** `node --check` 9 prototype JS files: `PASS` (0 lỗi); browser interaction/visual/a11y vẫn `DEFERRED_HOME`.

## UI-006 — 2026-12-11

- **Status:** `PARTIAL` — prototype Agent sidebar đã chỉnh hierarchy composer, overflow, session tabs, timeline/checkpoint details và narrow-width overflow handling.
- **Orb:** dùng asset owner-provided cục bộ `prototype/assets/orb/orb_robot.gif`, mapping 8 state hiện hữu, status text tách khỏi mascot và static fallback cho reduced motion/hidden/asset error.
- **Verification:** `node --check` cho 9 prototype JS files: `PASS` (0 lỗi); không có prototype regression runner riêng được phát hiện.
- **Deferred:** browser interaction/visual/a11y verification và asset animation behavior vẫn `DEFERRED_HOME`; không dùng network, localhost hay external asset.

## Defects and remaining debt

- **Browser debt:** Agent draft reload sau fix, font scaling và detailed text-overflow stress vẫn chờ Owner xác nhận policy localhost/Playwright.
- No Critical/High defects observed in the executed scenarios.
- Font scaling, detailed text-overflow stress, post-fix draft reload and native runtime remain unverified.
- M0-HOME-001 prerequisites/MSVC verification remain `DEFERRED_HOME`; no Rustup/Cargo commands were used.
- Verification debt details: `docs/architecture/VERIFICATION_DEBT.md` and `docs/architecture/BUILD_VERIFICATION_QUEUE.md`.
- UI-007 latest offline evidence: node --check 11 prototype JS files passed; prototype/tests/ui007_regression.js passed 5 checks. Browser/runtime verification remains DEFERRED_HOME.
- UI-008 latest offline evidence: dedicated synthetic Code Review workspace added with unified/side-by-side modes, file navigation, session/turn grouping, execution log, staged-state simulation and explicit commit confirmation. `node --check` passed for 11 JS files; UI-007 regression 5 checks and UI-008 review 5 checks passed. Browser/native/Git verification remains `DEFERRED_HOME`.
- UI-009 latest offline evidence: standalone CLI contract added to existing Agent Runtime spec; Agent workspace now exposes a synthetic CLI preview with bounded slash-command output, approval-safe `/undo`, cancellation `/stop`, model/context/diff summaries and no shell execution. Syntax/regression verification recorded below; native/terminal/browser verification remains DEFERRED_HOME.
- UI-009 verification result: 12 prototype JS files passed `node --check` (0 failures); `ui007_regression.js` passed 5 UI-007 + 5 UI-008 checks; `ui009_cli_preview.js` passed 6 checks. Real terminal/runtime/browser remain DEFERRED_HOME.
- UI-010 latest offline evidence: Agent workspace now exposes synthetic Context Inspector and Permission/Execution controls using existing session state; mandatory/optional context, revisions, estimate separation, approval lifecycle and cancellation/reconciliation are labeled. Native mapping is documented; no backend capability was added.
- UI-010 verification result: 13 prototype JS files passed `node --check` (0 failures); UI-007/UI-008 regression passed 10 checks, UI-009 CLI regression 6 checks and UI-010 context/controls regression 13 checks. Native/browser/provider verification remains DEFERRED_HOME.
- UI-010-HOTFIX: root cause confirmed as missing nested flex min-height/scroll ownership; fixed with `agent-panel`/conversation wrapper constraints and bounded composer overflow. Floating notification toolbar/DND removed; compact status bell retained and preferences moved to Settings > Notifications. Browser matrix remains DEFERRED_HOME.
- UI-010-HOTFIX verification: 14 prototype JS files passed `node --check` (0 failures); UI-007/UI-008 10 checks, UI-009 6, UI-010 context 13 and hotfix layout 7 checks passed. Browser matrix remains DEFERRED_HOME.
- UI-011 — Monolith v2.0: `DRAFT_PENDING_VISUAL_APPROVAL`. Applied a prototype-only premium Agentic Minimalism visual layer via existing tokens/shell/view styles; functionality and native architecture preserved. No Design Freeze declared.
- UI-011 verification: 15 prototype JS files passed `node --check` (0 failures); UI-007/UI-008 10, UI-009 6, UI-010 context 13, hotfix 7 and UI-011 visual-system 12 checks passed. Browser/owner visual approval remains pending.
- UI-011 additional acceptance: structural redesign completed (Agent overflow hierarchy, inline Plan, context chips, flatter review and fixed conversation/composer ownership); existing 36 regression checks preserved and UI-011 adds 12 targeted checks. Source inventory refreshed in `docs/architecture/SOURCE_INVENTORY.md`. Status remains `DRAFT_PENDING_VISUAL_APPROVAL`.
- UI-011 final static verification after structural refinement: 15 JS files syntax PASS (0 failures); existing 36 checks PASS (UI-007/UI-008 10, UI-009 6, UI-010 context 13 + hotfix 7) and targeted UI-011 visual 12 PASS.
- UI-011-FIX: `PARTIAL` — refined Agent hierarchy structurally: 30–32% large-panel default, Agents header/tabs/history, composer-owned modes/model, inline plan/tool activity, compact review/composer, context removal, Agent-hosted Orb and no empty execution panel. `DRAFT_PENDING_VISUAL_APPROVAL` preserved.
- UI-011-FIX verification: 9 prototype JS files syntax PASS (0 failures); 48 prior checks PASS plus 12 targeted checks PASS = 60 total.
- UI-011-FIX-02: Orb collision root cause was legacy fixed/absolute positioning plus inline offset. Dedicated 42px flex row above composer now owns the Orb; row collapses when empty. Playwright bounds at 1280x720, 1440x900 and 1920x1080 show no intersections with adjacent controls or bars; History/close clicks succeeded. Targeted Orb checks: 8 PASS.
- UI-011-FIX browser verification sau Owner authorization: Live Server hiện hữu `http://127.0.0.1:5500/prototype/` được kiểm tra bằng Playwright MCP; đã sửa Orb bị giữ inline `right` cũ nên nằm ngoài Agent panel. Xác nhận DOM/console/responsive tại 1280x720, 1440x900, 1920x1080; composer chạm status bar nhưng không che, Orb nằm trong Agent panel, notification/DND không nằm trong Agent workspace, reduced-motion tắt CSS animation. Console mới: 0 error; 60 regression + 9 JS syntax vẫn PASS.
- Còn mở: visual owner approval, browser DPI 100/125/150/200%, taskbar/zoom, toàn bộ 9 routes/overlays và native GPUI/Cargo vẫn `DEFERRED_HOME`; không declare Design Freeze.
- UI-011-FIX-03: root cause confirmed as mouse-only document listeners, full render on every move, absent pointer capture/cancel cleanup, and Agent CSS 30–32vw hard cap. Repaired all three splitters with pointer lifecycle, direct visual sizing, viewport clamps, keyboard/double-click support and existing per-project/mode persistence. Playwright actual mouse verification passed at 1280×720, 1440×900 and 1920×1080; composer/Orb remained visible.
- UI-011-FIX-03 verification: 9 syntax files PASS; existing 60 regression checks plus 13 targeted resize checks PASS; console 0 new errors. Native/Cargo and DPI/taskbar/zoom remain `DEFERRED_HOME`.
- UI-011-FIX-04: root cause confirmed as intrinsic flex sizing in the composer footer plus a stale 360px width migration; narrow panels now use container-query mode selection, bounded grid controls, wrapping chips and changed-file rows, while wide panels retain segmented modes.
- UI-011-FIX-04 verification: actual Playwright mouse drags reached 260/300/360/420/500/600px; narrow mode/model/send/stop/chip/Orb checks and long synthetic EN/VI labels passed, console errors 0. Node syntax and all 94 checks passed; DPI/taskbar/zoom, full route audit, owner visual approval and native validation remain `DEFERRED_HOME`.
- IDE-CORE-001: `AUDIT_COMPLETE_STATIC` — audited 14 conventional capability groups against local Zed source and prototype: 9 ADAPT, 3 INHERIT, 1 mixed INHERIT+ADAPT and 1 IMPLEMENT; 0 UNSUPPORTED. Native runtime proof: 0 in OFFICE_MODE; blockers are HOME_MODE build/runtime, real IDE integrations, Quick Open, keymap conflicts and Orbit context/event bridge.
- IDE-CORE-001 order: native shell/workspace/project restore → filesystem/save/buffer/tabs/splits → editor/input/search/keymap → terminal/Problems → Git → LSP → debugger/extensions/settings → Orbit context/permission bridge. No capability is marked native PASS from source presence.
- IDE-CORE-002-PREVIEW: `PROTOTYPE_PASS_NATIVE_DEFERRED` — synthetic Explorer CRUD/context menus, editable buffers, dirty/save/save-all, undo/redo, Quick Open and Agent context attachment implemented without workspace writes. Playwright verified core flows; 9 JS syntax + 94 prior checks + 23 targeted checks pass. No application exception observed; one Playwright wrapper message reports an already-handled confirmation dialog. Native filesystem/editor/permission integration remains `DEFERRED_HOME`.
## IDE-CORE-003-PREVIEW — 2026-12-11

- **Status:** `PROTOTYPE_PASS_NATIVE_DEFERRED`; professional synthetic editor layer added without native Rust or workspace-file mutation.
- **Editor:** bounded escaped token mirror for Rust/HTML/CSS/TypeScript/JSON/Python/Markdown/plaintext, dynamic gutter/line mode, active line, diagnostics/Git markers, bracket/color presentation, bounded fold control, breadcrumbs, per-file cursor/scroll state, editable textarea, Tab indentation, undo/redo and `Ln/Col` status.
- **Settings:** persisted synthetic controls for font family/size/line height, line numbers, active line, bracket/color/folding/breadcrumb/Git gutter; inline blame and whitespace are explicitly native-only.
- **Evidence:** `node --check` all prototype JS PASS; existing 117 checks PASS (UI-007..UI-011 + IDE-CORE-002); IDE-CORE-003 targeted 34 checks PASS. Playwright Live Server verified edit/undo/redo, HTML/CSS tokens/swatches, settings reload and 1280x720/1440x900/1920x1080 overflow-free layout; one requested Rust screenshot captured.
- **Native/debt:** Zed reuse is mapped to editor/language/theme/settings symbols; native compilation, real buffers/filesystem/LSP/Git, IME/clipboard, folding mapping, large-buffer performance, DPI/zoom/taskbar, all routes/overlays, accessibility and owner visual approval remain `DEFERRED_HOME`; no Design Freeze.
- IDE-CORE-003-PREVIEW-FIX-01: `PROTOTYPE_PASS_NATIVE_DEFERRED` — đã sửa root cause renderer projection cũ làm mất row wrappers, heuristic fold cố định, glyph folding và spellcheck native. Projection hiện dùng range start/end, visible-line map, source-preserving edit mapping, caret clamp và gutter/code alignment.
- Browser evidence: Live Server `127.0.0.1:5500/prototype/` kiểm tra Rust expanded/collapsed (2 screenshot cùng file), nested/adjacent CSS folds, per-file fold state, edit khi fold, undo/redo, caret hidden-line clamp, typography, spellcheck, overflow tại 1280x720/1440x900/1920x1080 và browser zoom thao tác thực tế. DOM checks PASS; console chỉ còn wrapper `dialog.accept ... already handled`, không có app exception.
- Offline evidence: 9 `node --check` PASS; 173 regression checks PASS gồm IDE-CORE-003-FIX-01 22 checks; `DESIGN_TOKENS.json` parse PASS. Native Rust/GPUI, IME/clipboard, DPI/taskbar, large-buffer và provider/runtime vẫn `DEFERRED_HOME`; không đóng verification debt.
## AGENT-RUNTIME-001 — Shared Agent Runtime Integration — 2026-12-13

- **Trạng thái:** `PASS_WITH_RUNTIME_LIMITATIONS`.
- Đã triển khai `AgentSessionDriver` dùng chung trong `orbit_agent`: session/turn, Ask/Agent/Plan/Queue, context, task scheduling, routing/Zero Cost Lock, gateway streaming, permission approval/denial, cancellation, bounded typed events và read model.
- GPUI `AgentPanel`/management surface hiện nhận `RuntimeReadModel` thật; không tạo provider, tool executor, shell, MCP hay file mutation thực.
- Xác minh: 111 test domain pass (10 runtime + 101 existing domain), focused `agent_ui::orbit_management` 5/5 pass, fmt check pass, targeted Clippy `orbit_agent`/`agent_ui` với `-D warnings` pass, `cargo check -p zed --bin orbit` pass, `git diff --check` pass. Toàn bộ 615 test `agent_ui --lib` không phải gate runtime đã có 165 pass/450 fail do fixture/runtime Zed nền; không dùng làm PASS claim.
- Integrity: `native/Cargo.lock` SHA-256 `fedd261e29cbc1b8342ec310d73354bff45a3882940999cbce0e64fe5ea68b77`; không thêm dependency mới.
- Giới hạn còn mở: runtime hiện in-memory, chưa có durable restart/recovery store; provider/executor chỉ synthetic; chưa release build hoặc launch. Bước tiếp theo: AGENT-RUNTIME-002 cho worker lifecycle và adapter CLI/GPUI có kiểm soát.

## AGENT-RUNTIME-002 — Runtime Worker & Client Integration — 2026-12-13

- **Trạng thái:** `PASS_WITH_RUNTIME_LIMITATIONS`.
- `AgentRuntimeWorker` hiện sở hữu duy nhất `AgentSessionDriver` trên worker thread; command queue bounded, typed ticket, cooperative shutdown/cancellation và explicit backpressure.
- Event bridge bounded có stream coalescing, critical-event preservation và `snapshot_required`; thêm `GpuiRuntimeClient` và `CliRuntimeClient` dùng cùng command/event contract.
- `AgentPanel` đã chuyển ownership sang worker; mode và management inspection đi qua GPUI adapter/read model authoritative. Provider/tool defaults vẫn unavailable/fail-closed.
- Xác minh: 118 domain tests PASS (17 runtime/worker + 101 existing), focused management 5/5 PASS, fmt/Clippy/check/zed PASS; 3 representative `agent_ui` failures xác nhận thiếu `settings/default.json`, không phải Orbit logic.
- Giới hạn: event consumer GPUI đầy đủ và durable/cross-process ownership còn mở; không provider thật, shell/MCP/file side effect, release build hoặc launch. Bước tiếp theo: `GATEWAY-001`.

## GATEWAY-001 — Real AI Provider Integration — 2026-12-13

- **Trạng thái:** `PASS_WITH_LIVE_INFERENCE_NOT_RUN`.
- Đã thêm adapter P0 Groq/OpenRouter dựa trên OpenAI-compatible Chat Completions/SSE, policy HTTPS/destination/redirect/timeout, bounded prompt/event, credential redaction và background stream sink vào `AgentRuntimeWorker`.
- Zero Cost Lock được truyền qua `ProviderRequest` và adapter fail-closed khi không bật; lỗi transport/unknown không replay tự động. Chưa bật provider mặc định, chưa đọc Zed credentials và chưa chạy live inference.
- Xác minh: 125 test Orbit PASS (24 `orbit_agent` unit + 101 tests hiện hữu); 7 provider fixtures PASS gồm auth/serialization, unicode/usage/DONE, 401/403/429/5xx, malformed/incomplete stream, oversized SSE, destination policy, Zero Cost Lock, background delivery và cancellation; fmt, Clippy `orbit_agent`, check và `zed --bin orbit` PASS.
- `Cargo.lock` chỉ cập nhật dependency metadata cho các crate workspace đã tồn tại; SHA-256 hiện tại `d9562fe4b2ba8305070cb79e8553a7ce2d9aaf8ca37a73b9f02cd70b33133639`.
- Live inference: `LIVE_INFERENCE_NOT_RUN` do chưa có owner authorization, credential hợp lệ và bằng chứng zero-cost/quota hiện hành. Durable credential storage, model discovery/cache và full GPUI conversational consumer vẫn là debt; bước tiếp theo sau khi Owner duyệt là `STORE-001`.

## STORE-001 — Durable Persistence & Recovery — 2026-12-13

- **Trạng thái:** `PASS_WITH_RECOVERY_LIMITATIONS`.
- Thêm crate `orbit_store` dùng `sqlez`/SQLite WAL, schema version 1, foreign keys, savepoint writes, integrity check, typed records cho session/turn/task/journal/quota và redaction credential-like tokens.
- `AgentSessionDriver` và `AgentRuntimeWorker` có đường store tùy chọn; session/turn/task intent được ghi trước side effect phù hợp, stream response và task lifecycle được cập nhật, restart nạp session/turn/task an toàn; running/unknown, approval-pending, paused và terminal task không tự replay.
- Xác minh: 92 targeted tests PASS (25 unit `orbit_agent`, 11 context, 28 domain, 11 gateway, 8 recovery, 6 permission, 3 `orbit_store`), fmt check, targeted Clippy `orbit_store`/`orbit_agent`, `cargo check --bin orbit` PASS; Cargo.lock SHA-256 `87190c167bae0d97e88ca929bed7859d265f39f2f91e787a85c7d929a49cab79`.
- Giới hạn còn mở: chưa có crash/process-interruption harness thực, chưa tích hợp đầy đủ journal/checkpoint/usage durable với mọi gateway transition, chưa xác minh cross-process ownership/GPUI restore và chưa release build/launch. Bước tiếp theo: `TOOL-RUNTIME-001`.

## TOOL-RUNTIME-001 — Controlled Coding Tool Runtime — 2026-12-13

- **Trạng thái:** `PASS_WITH_RUNTIME_LIMITATIONS`.
- Đã thêm typed `ToolRegistry` cho read/list/search/metadata, create/edit/patch/rename/create-dir/delete, explicit command, diagnostics-unavailable và Git status/diff; mọi path đi qua workspace boundary canonical/containment, bounded I/O, binary/credential protection, case-collision và symlink/reparse rejection.
- Command chỉ nhận executable/cwd/env rõ ràng, chặn shell/package-manager/elevation/network-shaped execution, giới hạn output/timeout/cancellation; mutation được kiểm tra permission, ghi durable intent trước side effect và trả outcome typed fail-closed.
- Review ledger ghi session/turn/task/attempt/action và revision; undo hiện chỉ cho file agent-created khi revision còn khớp, xung đột trả `Conflict`, không dùng Git reset/clean.
- Xác minh: `orbit_store` + `orbit_agent` 97 tests PASS; fmt check, Clippy `orbit_store`/`orbit_agent` `-D warnings`, `cargo check --bin orbit` PASS. `native/Cargo.lock` SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- Giới hạn còn mở: chưa có dirty-buffer/editor bridge, diagnostics/LSP executor, symlink privilege fixture, cross-process/OS sandbox proof, Git helper fixture và review accept/reject/hunk UI đầy đủ; chưa release build/launch. Bước tiếp theo: `REVIEW-001`.

## REVIEW-001 — Safe Change Review Foundation — 2026-12-13

- **Trạng thái:** `PASS_WITH_REVIEW_LIMITATIONS`.
- Change record hiện giữ session/turn/task/attempt/action, path/revision, origin và disposition `Pending/Accepted/Rejected/Conflict`; reject chỉ gọi boundary undo đã kiểm tra revision, accept không tạo side effect.
- Xác minh: 97 Orbit tests PASS sau integration, fmt check, Clippy targeted `-D warnings`, `cargo check --bin orbit` PASS; không dùng reset/clean/remote và không launch executable.
- Giới hạn còn mở: chưa nối native dirty buffer/user-origin events, unified/side-by-side hunk model và navigation/grouping UI, Git fixture/helper audit, durable review disposition sau restart và undo cho Modified/Deleted/Renamed. Bước tiếp theo: `SKILLS-MCP-001` sau khi owner duyệt phạm vi review còn lại.

## ORBIT-MASTER-REVIEW-001 — 2026-12-13

- **Trạng thái:** `IMPLEMENTATION_REVIEW_FIXED_WITH_OPEN_DEBT`.
- Reconciliation thực tế: `GATEWAY-001` `IMPLEMENTED_VERIFIED` (headless; live inference chưa chạy); `STORE-001` `PARTIAL`; `TOOL-RUNTIME-001` `PARTIAL`; `REVIEW-001` `PARTIAL`; `SKILLS-MCP-001` `NOT_IMPLEMENTED`; `CLI-001` `PARTIAL` (Orbit identity/profile có, chưa dùng shared Agent Runtime); `MONOLITH-NATIVE-003`, `INTEGRATION-001`, `QA-001` `NOT_IMPLEMENTED`; `PERFORMANCE-001` `IMPLEMENTED_UNVERIFIED`; `RELEASE-001`, `FINAL-HANDOFF` `DEFERRED_MILESTONE`.
- Đã sửa D01/P1: Agent command tool dựa denylist nhưng không có OS sandbox; public tool boundary hiện trả `Unavailable` và không chạy command. Regression: command fixture PASS.
- Đã sửa D02/P1: lỗi review/journal sau side effect bị trả generic error; nay giữ action `OutcomeUnknown`, event/result fail-closed. Regression: mutation/store boundary PASS; process-interruption/store-failure harness vẫn mở.
- Đã sửa D03/P1: change record lấy turn mới nhất thay vì turn của task; thêm `task_turns` binding và regression hai-turn PASS.
- Đã sửa D04/P2: ADS/device-name Windows và boundary error classification; regression path fixture PASS.
- Verification mới: pinned Rust 1.100.0 MSVC, `cargo test --offline --locked -j 1 -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -p orbit_store`: **135 passed, 0 failed, 0 ignored**; Clippy toàn bộ 5 crate `-D warnings`, fmt, `cargo check --bin orbit`, `git diff --check` PASS. Cargo.lock SHA-256 không đổi: `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- Còn mở: durable journal/checkpoint/quota/review restore và process crash harness, native dirty-buffer bridge, Git/LSP/MCP fixtures, full review UI, GPUI event consumer, CLI shared-runtime lifecycle, agent_ui environment failures (165/615 historical), native GUI/live provider/release acceptance.
# ORBIT-PRE-RELEASE-002 - 2026-12-16

- Classification: `MVP_PARTIAL`. Native development integration advanced without release compilation, packaging, signing, Windows configuration change, commit or push.
- Implemented: native `InspectDiagnostics` now uses the existing Zed/GPUI project diagnostics collector through the production buffer bridge and returns bounded diagnostic text; GPUI and CLI runtime clients expose non-blocking event draining; CLI prompt paths consume and print actual runtime events.
- Verification: `orbit_agent` lib **60 passed, 0 failed**; pinned offline check for `orbit_agent`, `orbit_cli`, `agent_ui`, fmt `--check`, and Clippy `-D warnings` for all three PASS. CLI `--help`, isolated `status`, and isolated `ask` PASS; `ask` observed `SessionUpdated` and `TurnUpdated`. `git diff --check` PASS.
- Integrity: `native/Cargo.lock` unchanged, SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`; only the three scoped source files are modified. One malformed environment probe used the default CLI profile once; no deletion or credential/remote operation occurred, and verification was repeated with a disposable profile.
- Remaining debt: native diff artifact/hunk navigation/review actions and continuous GPUI event subscription are not verified; live provider/MCP transport, full CLI matrix, performance measurements and the bounded `agent_ui` completion hang remain open. Existing 169-test baseline is reused, not rerun. Release readiness remains `MVP_PARTIAL`.

# ORBIT-PRE-RELEASE-003 - 2026-12-16

# ORBIT-CORE-ACCEPTANCE-001 - 2026-12-16

# NATIVE-REVIEW-CLOSURE-001 - 2026-12-16

## NATIVE-REVIEW-CLOSURE-001 RESUME - 2026-12-17

- Classification remains `NATIVE_REVIEW_PARTIAL`: a disposable test-only fixture now runs the actual `AgentRuntimeWorker` and creates/edits multiple files, including separated hunks, through the typed mutation boundary.
- `OrbitDiffPane` is exercised with the real project buffer and durable `ChangeRecord`s; review controls have deterministic debug selectors. Accept/Reject and restart restoration are verified through the pane's production `submit_review` path. GPUI `simulate_click` did not dispatch to these Button handlers, so native mouse-click acceptance is not claimed.
- Verification: native fixture `1/1`; consolidated Orbit regression `169/169`; targeted `cargo check`, fmt, Clippy `-D warnings`, and `git diff --check` PASS. `native/Cargo.lock` SHA-256 remains `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- Remaining debt: actual running-executable review clicks, dirty-buffer/user-edit conflict, rename/delete native presentation, and full `agent_ui` regression remain unverified. No release build, launch, provider/MCP call, or OS-level sandbox claim was added.

- **Classification:** `NATIVE_REVIEW_PARTIAL`. Root cause of the previous gap was confirmed: `orbit_management` exposed only `ChangeRecord` metadata, while the existing `AgentDiffPane` was hard-wired to `AcpThread::action_log`; Orbit records were never connected to `BufferDiff`/`SplittableEditor`.
- Implemented Orbit native diff pane using existing `BufferDiff`, `MultiBuffer`, `SplittableEditor`, read-only original buffer and actual project buffer; added file open, previous/next hunk, Accept, Reject, Undo, evidence-unavailable and conflict/outcome states. AgentPanel now opens the Orbit durable store at `paths::database_dir()/orbit.sqlite`.
- Verification: consolidated pinned offline regression **169/169**, focused `agent_ui::orbit_management` **5/5**, affected check, fmt, Clippy `-D warnings` and diff-check PASS. Debug build exit 0 in 2m33s; artifact `native/target/debug/orbit.exe`, 484,425,216 bytes, SHA-256 `86e39a893a38e056960c21170c2c253f9a5cd1f07d952bd49bd1a8f5a67ce585`, PE `Orbit Dev` 1.31.0.
- Native smoke: rebuilt Orbit opened the disposable workspace in Restricted Mode and closed without a remaining process. No deterministic Agent `ChangeRecord` fixture was available inside the native worker, so actual diff/review button clicks, conflict fixture and restart disposition were not claimed PASS; one startup screenshot was captured, no review screenshot.
- Acceptance matrix: scenarios 11/12 are backend-verified by regression; 1-10, 13-15 have implementation/backend evidence but remain native-unverified because the production UI consumer was not exercised with a real Agent mutation fixture. Next action: owner-assisted native fixture exercising one create/modify record through Review, then click/restart verification.

- **Classification:** `CORE_WORKFLOW_PARTIAL`. Scoped diagnostics integration is implemented and verified; the complete native core workflow is not yet accepted.
- `InspectDiagnostics` now returns typed records preserving path, start/end range, severity, message and source through the existing native project buffer service. The existing formatted diagnostics path remains unchanged.
- Verification after the change: `orbit_agent` 125 targeted tests passed; `agent_ui::orbit_management` 5/5 passed; offline locked `cargo check`, fmt, Clippy `-D warnings` and `git diff --check` passed. Existing 169-test Orbit baseline remains prior evidence, not re-counted as a new run.
- Remaining acceptance blockers: Orbit `ChangeRecord` is not connected to the native `buffer_diff`/editor hunk viewer; unified/side-by-side navigation, Accept/Reject/Undo controls, conflict UX and review-action persistence across native restart remain unverified. Full conversation/command/CLI lifecycle and post-change native E2E remain incomplete.
- No release build, packaging, provider/MCP network call, executable launch, Windows configuration change, commit or push was performed in this task.

- **Classification:** `MVP_PARTIAL`. Completed feasible runtime/profile/identity workstreams without release compilation, packaging, signing, commit or push.
- **Continuous runtime:** AgentPanel now owns one background GPUI event subscription using the existing bounded `wait_for_events` Condvar path, refreshes the shared Orbit management read model through `WeakEntity`, and stops when the view is destroyed. Focused management tests pass 5/5.
- **Identity/profile:** Windows resource metadata now reports `Orbit Dev` while preserving `Copyright 2022 - 2025 Zed Industries, Inc.`. Verification mode requires `ORBIT_REQUIRE_DISPOSABLE_PROFILE=1`, `ORBIT_PROFILE_MODE=disposable` and an explicit non-default absolute `ORBIT_PROFILE`; missing configuration failed closed and disposable status succeeded.
- **Native acceptance:** final development build `cargo +1.100.0-x86_64-pc-windows-msvc build --offline --locked -j 1 -p zed --bin orbit` PASS in 2m37s. Artifact `native/target/debug/orbit.exe`, 483,960,320 bytes, SHA-256 `52c1891b0833092ad726d018b8dd54155b969633a7cd6ac7452556eb7a5a84c7`; PE metadata `Orbit Dev`, version `1.31.0+dev.068d96f532ad6600db1e67b49bba1e4a8681474d`. Disposable launch created `Orbit-Editor-Stable`, window responsive, graceful close PASS.
- **Verification/performance:** consolidated pinned offline regression **169 passed, 0 failed**; focused `agent_ui::orbit_management` 5/5; fmt/check/Clippy/diff PASS. Correct CLI artifact measurements: help 55.42 ms, status 184.29 ms, ask 125.81 ms. Cargo.lock unchanged at `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- **Remaining debt:** native diff/review workflow, structured diagnostics/navigation, full CLI command/approval/streaming/recovery lifecycle, live provider/MCP transport, actual MCP durable execution, and full `agent_ui` regression remain open. Known context-completion hang remains UNKNOWN after bounded source inspection; no timeout/skip workaround was added. Release readiness remains `MVP_PARTIAL`.

## NATIVE-REVIEW-CLOSURE-001 FINAL ACCEPTANCE — 2026-12-18

- **Classification:** `NATIVE_REVIEW_PARTIAL`. The minimum production fix was applied in `orbit_agent/src/runtime.rs::undo_change`: successful Undo now persists the resulting `Rejected` disposition before returning.
- **Click root cause:** GPUI `simulate_click` dispatches mouse down/up, but the test had no preceding mouse-move to establish the Button hitbox hover/capture state. Existing production `ButtonLike` wiring was intact; the fixture now uses mouse-move plus click and does not call `submit_review` directly.
- **Actual event path:** the existing deterministic AgentRuntimeWorker fixture passes `1/1` with Open, Previous hunk, Next hunk, Undo, Reject-conflict, Accept, duplicate-action and restart assertions. Undo restores `fixture.txt` on disk; `second.txt` reports `Conflict` and preserves user content; unrelated user file remains unchanged.
- **T01–T15 matrix:** T01 PASS scoped, T02 PASS scoped, T03 PARTIAL (multiple records present but management-level file navigation is not exercised), T04 PASS, T05 PASS, T06 PARTIAL (clean Reject backend evidence; native click only exercised on conflict), T07 PASS scoped, T08 PASS scoped, T09 OPEN (production dirty-buffer guard exists but review-pane end-to-end unsaved-buffer evidence is absent), T10 PASS, T11 PASS backend, T12 PASS backend, T13 PASS scoped fixture restart, T14 PASS explicit unavailable/backend, T15 PASS scoped.
- **Verification:** pinned offline locked Orbit regression `169/169`; affected native fixture `1/1`; `cargo check` for `orbit_agent`, `agent_ui`, `zed --bin orbit`; fmt; Clippy `-D warnings`; and `git diff --check` all exit 0. Full `agent_ui --lib` remains NOT_RUN/known-hang debt.
- **Native smoke:** `native/target/debug/orbit.exe` built exit 0, 484,429,312 bytes, SHA-256 `14d13cc45f8e4e1c1ec586602206be4f359618ad778d85c6fa5b77be663140ba`, PE Amd64/LargeAddressAware/WindowsCui, version `1.31.0`; disposable startup opened Restricted Mode and closed gracefully. No review record was fabricated or injected into the running profile.
- **Remaining blockers:** no running-executable Review Changes interaction with genuine fixture records, no end-to-end T09 dirty-buffer review test, rename/delete native presentation remains explicitly unavailable, and full `agent_ui` regression remains unverified. Windows configuration, Cargo.lock, provider/MCP network and OS-sandbox claims are unchanged; no release/package/commit/push was performed.

## NATIVE-REVIEW-CLOSURE-001 REMAINING GATES — 2026-12-18

- **Step A / T09:** `BLOCKED_BY_OWNER_ASSISTANCE`. The production dirty/external-buffer guard remains fail-closed, but the available test path cannot safely connect a genuine Agent-generated durable profile to the running executable and then make unsaved native-buffer edits without fabricating records or adding a second harness. No T09 PASS claim is made.
- **Steps B/C:** `NOT_STARTED_BY_DEPENDENCY`; T03 management navigation and T06 clean native Reject require T09 PASS first.
- **Running executable evidence:** previous debug artifact remains valid; disposable startup reached Restricted Mode and closed gracefully. The existing `D:\orbit-native-review-closure-001-profile` is startup-only and must not be treated as a review fixture profile.
- **Owner-assisted command:** set `ORBIT_REQUIRE_DISPOSABLE_PROFILE=1`, `ORBIT_PROFILE_MODE=disposable`, and `ORBIT_PROFILE` to the genuine fixture profile, then run `D:\projects\orbit_ide\native\target\debug\orbit.exe --user-data-dir <FIXTURE_PROFILE> <FIXTURE_WORKSPACE>`.
- **Owner checklist:** open Review Changes → select each changed file → verify original/result → Previous/Next hunk → make an unsaved edit → Reject and Undo → confirm Conflict/no false success/disk and buffer preservation → perform clean Reject → restart the same disposable profile → verify Accepted/Rejected/Conflict persistence and no replay. Keep Restricted Mode; do not trust the workspace or use the normal profile.

## NATIVE-REVIEW-CLOSURE-001 ACCEPTANCE BLOCKER RESOLUTION — 2026-12-18

- **Classification remains:** `NATIVE_REVIEW_PARTIAL`. T09 was investigated with the native project-buffer APIs and the existing `AgentRuntimeWorker` fixture; it was not promoted to PASS.
- **Exact attempt:** `Buffer::edit` changed the opened project buffer without saving and `Buffer::is_dirty` confirmed dirty state; the worker was configured with `NativeBufferBridge`, whose receiver invoked `AgentPanel::execute_native_buffer_operation` through a GPUI task; the existing Undo Button was triggered via mouse-move plus click.
- **Result:** the experiment compiled, then the focused GPUI test remained at `running 1 test` without reaching an assertion or exit and was stopped after the bounded wait. This confirms a fixture bridge/scheduler deadlock in this path, not a valid T09 result. The experimental bridge wiring was reverted; no new production source change remains from this attempt.
- **Dependency gate:** T03 management changed-file navigation and T06 clean native Reject were not started because the task requires T09 PASS first. Existing 169/169 regression and fixture 1/1 evidence are reused; no new tests/build were claimed.
- **Matrix unchanged:** T01 PASS, T02 PASS, T03 PARTIAL, T04 PASS, T05 PASS, T06 PARTIAL, T07 PASS, T08 PASS, T09 OPEN, T10 PASS, T11 PASS backend, T12 PASS backend, T13 PASS scoped restart, T14 PASS explicit unavailable/backend, T15 PASS.
- **Stop:** no executable review evidence, OS configuration, provider/MCP network, dependency, release, commit or push action was added. The confirmed T09 scheduler blocker remains verification debt; the production fail-closed dirty-buffer guard remains source/backend verified.

## CONTINUOUS PRODUCT DEVELOPMENT HANDOFF — T03/T06 — 2026-12-19

- Owner-approved Option B removes the former T09 dependency for T03/T06. T09 remains `DEFERRED_PRE_RELEASE_BLOCKER`; running-executable Review acceptance remains deferred and the GPUI bridge/scheduler root cause remains unresolved verification debt.
- **T03 PASS (fixture scope):** the existing `OrbitManagementPanel` Review page received genuine `RuntimeReadModel` records; mouse-move plus click on the management changed-file control opened the matching `OrbitDiffPane`. Path, result text, Agent origin, session/turn attribution and unchanged Pending disposition were verified.
- **T06 PASS (fixture scope):** a new Agent modification with no user conflict was rejected through the native Button. The scoped production handler now reloads the open project buffer only after successful Accept/Reject/Undo outcomes; buffer text, disk text, durable `Rejected` state, UI outcome and safe duplicate click were verified. Unrelated review records remain unaffected.
- **New evidence:** `agent_diff::tests::test_native_review_uses_deterministic_agent_worker_fixture` = `1 passed, 0 failed` (617 filtered), with the existing deterministic AgentRuntimeWorker fixture. CMake was supplied from the installed Visual Studio path for this process only; no Windows configuration changed.
- **Matrix:** T01/T02/T03/T04/T05/T06/T07/T08/T10–T15 PASS within documented scopes; T09 OPEN/DEFERRED_PRE_RELEASE_BLOCKER. Overall Native Review remains `NATIVE_REVIEW_PARTIAL`; no executable or release acceptance is claimed.

## AGENT-CONVERSATION-STREAMING-CLOSURE-001 — 2026-12-19

- **Classification:** `AGENT_CONVERSATION_STREAMING_PARTIAL`. This identifier is registered because no canonical repository task ID existed. The shared Orbit runtime/backend is present, but the native AgentPanel still renders the inherited Zed `ConversationView`/ACP path; Orbit is currently connected to the mode bar, management read model, event refresh and native buffer bridge only.
- **Backend evidence newly executed:** `runtime::tests` **17/17 PASS** and `worker::tests` **8/8 PASS**. These cover session creation/isolation, prompt acceptance, mode boundaries, deterministic stream lifecycle, duplicate/stale events, cancellation, durable restart and safe unresolved shutdown. They are backend evidence, not native UI acceptance.
- **Native UI evidence:** no Orbit composer/send/history/stream rendering path is wired to `RuntimeEvent::StreamText` or Orbit session history. The existing inherited `agent_panel::tests::test_active_thread_serialize_and_load_round_trip` exceeded the 60-second bounded limit and was stopped; full `agent_ui` known-hang debt remains unchanged.
- **C01–C20 matrix:** C01 BACKEND PASS/UI NOT_VERIFIED; C02 BACKEND PASS/UI NOT_VERIFIED; C03 BACKEND PASS/UI NOT_VERIFIED; C04 BACKEND PASS/UI NOT_VERIFIED; C05 NOT_VERIFIED; C06 BACKEND PASS/UI PARTIAL; C07 BACKEND PASS/UI NOT_VERIFIED; C08 BACKEND PASS/UI NOT_VERIFIED; C09 BACKEND PASS/UI NOT_VERIFIED; C10 BACKEND PARTIAL/UI NOT_VERIFIED; C11 BACKEND PASS/UI NOT_VERIFIED; C12 BACKEND PASS/UI NOT_VERIFIED; C13 BACKEND PASS/UI NOT_VERIFIED; C14 BACKEND PASS/UI NOT_VERIFIED; C15 BACKEND PASS/UI NOT_VERIFIED; C16 BACKEND PASS/UI NOT_VERIFIED; C17 BACKEND PASS/UI NOT_VERIFIED; C18 BACKEND PASS/UI NOT_VERIFIED; C19 BACKEND PARTIAL/UI NOT_VERIFIED; C20 NOT_RUN.
- **Stop reason:** completing C04/C09/C20 safely requires a scoped Orbit conversation UI bridge (session history, composer submission, event-to-view streaming and cancellation ownership), which is not a small runtime test fix and would duplicate or disrupt the existing ACP ConversationView without an approved UI/architecture decision. No live provider, MCP, executable or release claim is made.
- **Overall:** Native Review remains `NATIVE_REVIEW_PARTIAL`; release gate remains `RELEASE_BLOCKED_BY_NATIVE_REVIEW_ACCEPTANCE`; product remains `MVP_PARTIAL`.

## CONTINUOUS PRODUCT DEVELOPMENT HANDOFF — FINAL VERIFICATION — 2026-12-19

- T03/T06 fixture scope remains PASS: `1 passed, 0 failed`, 617 filtered. Conversation backend remains PASS for `runtime::tests` 17/17 and `worker::tests` 8/8; native Orbit conversation UI remains PARTIAL.
- Post-fix verification: pinned Rust 1.100.0 MSVC `cargo check` for `orbit_agent`, `agent_ui`, `zed --bin orbit` exit 0; targeted Clippy `-D warnings` exit 0; fmt `--check` and `git diff --check` exit 0.
- Clippy fix was limited to removing two redundant `String::into()` conversions in `orbit_management.rs`; no manifest/dependency/Cargo.lock change. Lock SHA-256 remains `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- Classification unchanged: `NATIVE_REVIEW_PARTIAL`, `AGENT_CONVERSATION_STREAMING_PARTIAL`, overall `MVP_PARTIAL`; T09 is `DEFERRED_PRE_RELEASE_BLOCKER`. No executable/release/provider/MCP evidence, commit or push was performed.

## ORBIT-FINAL-SPRINT — M02 AGENT CONVERSATION BRIDGE CHECKPOINT — 2026-12-19

- M01 T03/T06 is `SKIPPED_ALREADY_VERIFIED` for this sprint: existing deterministic GPUI fixture remains `1/1` with actual management navigation and clean Reject dispatch; T09 remains a pre-release blocker.
- M02 is `AGENT_CONVERSATION_STREAMING_PARTIAL`: `AgentPanel` now renders a native Orbit conversation surface using the existing `MessageEditor`, shared `AgentRuntimeWorker` client, durable session read model, session creation/selection, prompt submission, cancellation, mode bar and runtime event status/transcript updates.
- Runtime read model now exposes durable turn prompt/response entries per session; this supports restart-visible history without a second store or event bus. No provider network or automatic external execution was added.
- New verification: runtime `17/17`, worker `8/8`, focused `orbit_management` `5/5`; pinned offline locked check for `orbit_agent`/`agent_ui`/`zed --bin orbit`, targeted Clippy `-D warnings`, fmt and diff-check PASS.
- Remaining M02 debt: native context attachment UI, model selection, plan/task/tool/approval timeline, provider-backed incremental stream E2E, and full native restart interaction remain unverified. Overall remains `MVP_PARTIAL` and `RELEASE_BLOCKED`.

## ORBIT-FINAL-SPRINT — M03 COMMAND/CLI CHECKPOINT — 2026-12-19

- M03 is `PARTIAL`: existing typed command boundary remains fail-closed when OS containment is unavailable; no unrestricted shell path was added.
- New verification: consolidated `orbit_agent` lib `60/60` PASS, including command permission/sandbox, timeout/cancellation/recovery, Zero Cost Lock, provider and Skills/MCP boundary fixtures. `orbit_cli` test target compiled and ran with `0` tests.
- Correct CLI binary was built in an isolated TEMP target because both native IDE and CLI targets use binary name `orbit`; build exit `0` after 16m48s. Disposable CLI `help`, `status`, and `ask` each exited `0`; `ask` recorded SessionUpdated/TurnUpdated and explicit provider dispatch.
- Remaining M03 debt: interactive history/context/model/approval/denial/command/cancel/EOF/Ctrl+C and IDE/CLI ownership matrix are not accepted. The earlier probe of native `target/debug/orbit.exe` was stopped as the wrong binary and is not evidence.

## ORBIT-FINAL-SPRINT — M04/M05 DETERMINISTIC GATES — 2026-12-19

- M04 Skills/MCP backend is `IMPLEMENTED_VERIFIED` within local deterministic scope: `skills_mcp::tests` `23/23` PASS for discovery/activation, bounded context, protocol/schema, identity, approval, disconnect/unknown-outcome and policy denial. Live MCP transport remains NOT_RUN/disabled.
- M05 provider adapters are `IMPLEMENTED_UNVERIFIED` for live use but deterministic transport scope passes: `providers::tests` `7/7` PASS for Groq/OpenRouter fixtures, stream/cancellation, endpoint approval, error classification and credential redaction. No live inference, credential use or paid fallback occurred.
- Product classification remains `MVP_PARTIAL`; mandatory T09, native conversation acceptance, complete CLI lifecycle, native E2E and release gates remain open.

## ORBIT-FINAL-SPRINT — T09 DIRTY-BUFFER CLOSURE — 2026-12-19

- Production fix: `OrbitDiffPane::submit_review` now fails closed before runtime dispatch when the native `MultiBuffer` is dirty, preserving unsaved user edits and leaving the durable change `Pending`.
- New fixture evidence: the existing deterministic Agent worker fixture performs an actual unsaved RHS editor edit, clicks the actual Reject Button, verifies `Pending`/Conflict UI, preserved buffer and disk content, reloads the clean buffer, then verifies clean Reject still succeeds. Result: `1 passed, 0 failed`, 617 filtered.
- T09 is now `PASS_SCOPED_GPUI`; the previous bridge/scheduler hang remains avoided and is not production evidence. Running-executable Review Changes acceptance, full `agent_ui` and rename/delete presentation remain release debt.
- Post-fix pinned check, targeted Clippy `-D warnings`, fmt and diff-check pass. Native Review remains `NATIVE_REVIEW_PARTIAL` only because executable acceptance is not yet verified.

- Consolidated regression after the T09 guard: `cargo test --offline --locked -j 1 -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -p orbit_store` = `169 passed, 0 failed`.

## ORBIT-FINAL-SPRINT — NATIVE DEBUG BUILD CHECKPOINT — 2026-12-19

- Correct native invocation from `native/` with pinned Rust 1.100.0 MSVC, offline/locked and `-j 1` completed successfully: `cargo +1.100.0-x86_64-pc-windows-msvc build --offline --locked -j 1 -p zed --bin orbit`; exit `0`, duration `2m46s`.
- The preceding root-directory invocation failed at link time because Cargo did not load `native/.cargo/config.toml`; Rust used `/MD` while the pinned WebRTC archive uses `/MT`, producing `LNK2038 RuntimeLibrary`/`LNK2005`. No source or dependency fix was required.
- Artifact: `native/target/debug/orbit.exe`, `480,234,496` bytes, SHA-256 `f64843eb0d6358b27dcb2306ce11e20cbf1e9f00b2398ec972a1665d85cf89f5`; PE x64, Windows CUI, version `1.31.0+dev.d866d0e2a42f590d979d00b1e7efac9bb5cf0310`.
- Debug runtime assets `conpty.dll` and `OpenConsole.exe` are present. No executable was launched; this is not release/package evidence. Cargo.lock remains unchanged at SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`.
- Classification remains `MVP_PARTIAL` / `RELEASE_BLOCKED`: running-executable Native Review, complete native conversation/CLI acceptance, full `agent_ui` known-hang debt and release packaging remain open.

## ORBIT-FINAL-SPRINT — Resume M02/M03

- Added active workspace file reference attach/remove, a scrollable transcript, explicit empty model state and session model preference through ExplicitPreferred. References and preference are in memory only. Default worker still needs provider and model registration and request dispatch. No native interaction acceptance yet.
- CLI implements /sessions, /history [session-id], /context, /tasks, /model, current-session /diff metadata and /stop cancellation. Interactive acceptance remains open.
- Clippy -D warnings passed for agent_ui, orbit_cli and orbit_agent. Targeted tests remove_file_by_public_id_preserves_ambiguous_entries and sessions_keep_distinct_turns_and_tasks passed separately (1/1 each). Historical 169/169 and debug binary predate these edits. Preserve Undo, executable review, streaming, recovery and release gates.

## FINAL SPRINT — Durable dispatch and session recovery

- Store schema v4 restores file references and preferred model. Library run passed 61 agent and 7 store tests before the latest dispatch changes. CLI loop tests passed 3/3 before scoped cancellation.
- Fixed queued prompt attribution and checkpoint objective. Added scoped cancellation, a per-session lifecycle, native transcript following, explicit saved-turn dispatch and provider/model injection at worker startup. The default IDE and CLI still supply no live provider configuration.
- New deterministic Groq worker test passed 1/1 with actual adapter, captured destination, stream completion and stored response. Clippy -D warnings passed for orbit_agent, agent_ui, orbit_cli and orbit_store. Native executable acceptance, CLI integration, provider provisioning and release gates remain open.

## FINAL SPRINT — CLI ownership and Review fixture

- CLI/CLI disposable profile probe passed. Second owner rejected (exit 1), restart history restored (exit 0). CLI now shares Windows profile resolution with IDE. Cargo.lock SHA-256 b1b232b8a7155cb6ce5780ee9a86a226e77d1569eccf0bbc9f4e0cd20fac194e adds workspace paths and release_channel edges. IDE/CLI pending.
- Windows child output truncation, nonzero exit and timeout test passed. Event subscription now parks asynchronously. Previously stalled active thread serialization test passed in 1.75s.
- GPUI deterministic Review passed with dirty Undo and Reject, including disposable export (1/1, exit 0). Temporary profile .tmpPDbIyE and workspace .tmpvdwOFa under user TEMP. Running IDE acceptance still pending.

## FINAL SPRINT — Integration, 2026-12-20
- Collected six-package regression after changing Windows ownership to database file identity. Exit 0, 177 passed, zero failed or ignored. This predates subsequent integration edits. Old binaries use incompatible locks. Do not mix versions on one profile.
- Real debug CLI in isolated profiles exercised both offline adapters through the default worker. Groq delivered three text chunks and Completed. OpenRouter stopped after one chunk, Cancelled. Restart restored preferred model and turn. Live transport remains disabled.
- Migration v3 to v4 and persisted task-turn restoration passed targeted tests. Initial Review export has invalid rollback bytes because redaction collapsed whitespace. Keep .tmpPDbIyE intact. Retest with fresh export after preserving whitespace and validating preimage hashes. Native acceptance and packaging still gated.

## FINAL SPRINT — Executable Review and corrective verification
- GPUI export verified restored content and pending Agent edits for accept/reject/undo/dirty. Profile %LOCALAPPDATA%\Temp\.tmpBQD5CI and workspace %LOCALAPPDATA%\Temp\.tmpWbP6tm. Read-only SQLite and disk hashes match all four preimages and edits. Old fixture retained.
- IDE in Restricted Mode showed three hunks. Next/Previous changed line 1→3→1. Accept persisted for change 6. Concurrent CLI rejected (exit 1). On Reject, window stopped responding with no recorded reversal intent. Close requested, only disposable PID 20208 stopped after nonresponse. File hashes unchanged. Repeat only outstanding interactions after UI worker wait fix.
- Fixed dropped file-open task, clipped toolbar, synchronous event inspection, prompt-derived title redaction and durable task binding. Explicit fake LSP startup resolves mentions regression (exit 0, 1 passed, 617 filtered, 2.55s). Scoped Clippy -D warnings passed for orbit_agent, orbit_store, agent_ui and orbit_cli. Pending integration regression and launch.


## FINAL SPRINT — 2026-12-26
- Prior debug IDE 374bad88 and CLI a4b5adff are separate builds. After UI worker fix, observed Reject, Undo, unsaved edit conflict, disk hashes after restart without replay, offline streaming and CLI deny/approve/cancel/restart. No current-source executable or live inference claim.
- Review rollback must retain its audit record without a new Agent proposal. First fix failed restored history count (2 vs 3). Revised to User/Accepted, testing persistence. Explicit Groq/OpenRouter worker configuration and isolated MCP validation under verification. Production wiring, current QA and release still open.

- Owner authorized IsolatedLocal only, explicit approval for connection and each call, no network or child processes. Added receipt checks, CLI commands, journal and restart regression. Pinned offline Cargo test -j 1 six Orbit packages exit 0, 188 passed. MCP subset 29 passed (included, not additive). Scoped Clippy -D warnings passed after try_update.
- Full agent_ui library exit 1, 614/618 passed, 4 failed, 0 ignored in 201.83s. Corrected active custom conversation rendering and native composer focus; checking Windows Skills keymap without removing assertions. Release gate remains blocked.

- Corrected four agent_panel failures, targeted 4/4 then cargo +1.100.0-x86_64-pc-windows-msvc test --offline --locked -j 1 -p agent_ui --lib -- --test-threads=2 from native exit 0, 618/618 in 130.28s. Scoped fmt, Clippy and git diff --check exit 0. CLI separate build resumed with child-process CMake path.

## 2026-12-26 — RELEASE_BLOCKED
- Owner confirms no verified live configuration. No external dispatch. Default clients start with no live models. Shared explicit registrations and offline adapters do not prove production discovery, current quota or real inference. Next gate requires approved credential reference, provider/model terms, fresh free eligibility and sufficient quota, then wire trusted configuration into default startup and verify with a synthetic prompt. No key in docs/chat.
- Debug IDE 1.31.0 native/target/debug/orbit.exe 485319680 bytes SHA256 9aeec5c6dfe943d01665e6f75b2f87fa319694ddd647b2558761d8359a787e2c. Disposable restored conversation, context, model and Review, CLI ownership rejected, IDE exit 0. Historical rollback entries remain unchanged. Current reversal attribution verified by regression, not a new executable reversal.
- Debug CLI 0.1.0 native/target/orbit-cli-dev/debug/orbit.exe 12596224 bytes SHA256 d8785a4dbbd68ef134afa433d445dcd5d0e756465e3a24cd4830b4f50061f3cb. Interactive MCP approved in-memory echo, deny, no pipe approval, restart journal 1 then 2 without reconnect/replay. Ask dispatch now explains required mode and preserves interactive session. Refreshed CLI tests 3/3, fmt and scoped Clippy exit 0.
- Debug samples before CLI error-message fix: status 128/119/121ms; simulated streaming 475ms first chunk after dispatch, cancellation 31ms. No production performance claim. Remaining production integration, final security/QA, performance and release acceptance open. No packaging or release started.

## M05 — Provider closure in progress
- Owner authorized two locked workspace edges for Windows Credential Manager and reqwest_client. Both default clients use opt-in ORBIT_LIVE_PROVIDER discovery on the shared worker. Only profile-scoped, unexpired grants tied to provider/model, prompt SHA-256 and next durable request ID are eligible. Disabled by default; no credential provisioned or live calls made. Running offline verification.

### Live authorization handoff (Windows, no secrets in files)
- Default startup has no live transport. From the intended non-disposable profile, CLI providers prints the next request ID and the exact Orbit target derived from SHA-256 of the canonical DB path, including channel. No generic Zed credential lookup. Only a process explicitly selecting ORBIT_LIVE_PROVIDER=groq or openrouter can resolve a matching generic Windows credential. No payment or fallback.
- The authorized credential provider must supply its UTF-8 JSON blob in Windows Credential Manager only. Required non-secret bindings are credential_reference, provider, model, request_id, prompt_sha256 (lowercase SHA-256 of approved synthetic UTF-8 input), verified_at_ms, expires_at_ms (UTC epoch, <=300000 ms window), context_limit, output_limit, remaining_requests >=1, remaining_tokens >=context_limit, access_authorized, terms_allowed, verified_free, available, chat, dispatch_authorized all verified true. Authentication material stays exclusively in the credential blob. OpenRouter requires a verified :free model. No arbitrary endpoint. Explicit Agent/Queue send only. Never infer eligibility from the model suffix or key presence.
- Live operation not tested. The owner has no verified grant. Synthetic tests do not establish current external cost, quota, network success or credential provisioning.

- Current regression from native/ pinned 1.100.0 offline locked -j 1 exited 0 for six Orbit packages (190/190, including two grant regressions and CLI tests) and agent_ui --lib (618/618 in 162.32s). Clippy --no-deps -D warnings passed after restoring policy status use. Fixture export .tmpM0xWfd and .tmpMIu6sQ validated via markers and hashes for changes 6–9. Symlink probe WinError 1314; no host modification.

- Current IDE dev build (4m17s, exit 0) SHA256 9d594e9212dac7732b82226ee257327194bca91cb4bd1c500f609d0ba0f03074, 487109120 bytes. Review change 6 Accepted, 7 Reject and 8 Undo restored exact original hashes. Reversal audit rows 10/11 User Accepted; pending 9 untouched. Journal 10→12 then 12 after restart, both processes exit 0. Timed warm workspace window detection 1130ms, close-to-window disappearance 390/385ms, idle five-second working set 201199616 private 66220032 CPU 6.25% one logical CPU during CLI build. No release claim.

## ORBIT-UI-001/002 - PRODUCT CORRECTION CHECKPOINT - 2026-12-26

- Confirmed the startup window defect. Restored `Windowed` and `Maximized` bounds were applied without constraining them to GPUI `visible_bounds`, which excludes the Windows taskbar. Added fail-safe size and origin clamping while preserving explicit `Fullscreen` bounds.
- Removed Orbit-facing upstream product surfaces in the current shell. Top menu is Orbit, About/Hide/Quit labels are Orbit, upstream repository and social help links are absent, unavailable Zed edit-prediction actions and hosted trial upsell are hidden by local-first policy, and the title-bar Sign In action is no longer rendered. Internal compatibility identifiers and license boundaries remain unchanged.
- Current-source native debug build from `native/` with Rust 1.100.0 MSVC, offline/locked and `-j 1` passed in 2m39s after the title-bar fix. Artifact `native/target/debug/orbit.exe`, 487099392 bytes, SHA-256 `71dac66047e7d7feef7c0dda5ab86223c816ba1f4a0558e77ae8953a2e5e7965`. Targeted fmt, check and `git diff --check` passed. Existing 190/190 Orbit and 618/618 agent_ui evidence remains valid and was not rerun.
- Targeted `cargo clippy --offline --locked -j 1 --no-deps -p title_bar -p workspace -p sidebar -p agent_ui -p zed --bin orbit -- -D warnings` passed in 7m43s. No source or Cargo.lock change resulted from this verification.
- Actual executable inspection with disposable profile `.tmpM0xWfd` and workspace `.tmpMIu6sQ` showed `New Orbit Agent Thread`, accessible Composer, offline model availability, Zero-cost lock and provider management. Maximize and restore were exercised without clipping. No release build was started.
- Product visual acceptance remains `HOLD`. Current native shell is still Zed-derived and needs owner-approved visual work. Proposed order, pending approval: ORBIT-UI-003 Native Workspace Shell, ORBIT-UI-004 Agent Workspace and Composer, ORBIT-UI-005 Orbit Settings and Provider Manager, ORBIT-UI-006 Native Design System and Editor UX, ORBIT-UI-007 Visual QA and Product Acceptance.
- Remaining blockers are live provider configuration and inference, complete interactive CLI/native conversation acceptance, unresolved upstream compatibility strings outside visible Orbit surfaces, symlink privilege debt and release packaging. No commit, push or PROJECT_CLOSED claim.

## ORBIT-UI-004 - VISUAL-FIRST NATIVE PREVIEW CHECKPOINT - 2026-12-26

- Baseline native screenshots were captured before the batch in `artifacts/visual-qa/native-2026-12-26`. Evidence covers the main workspace, editor, Review, Models, Observatory, Tasks, Providers, Skills/MCP and both light and dark editor states. Approved references are `docs/design/NATIVE_HANDOFF.md`, `docs/design/SCREEN_SPEC.md`, `docs/design/DESIGN_SYSTEM.md` and `docs/design/DESIGN_TOKENS.json`.
- Baseline comparison confirmed the native shell still diverges materially from Monolith v2.0. It lacks the required ActivityBar plus 240px contextual Sidebar and 360px AgentPanel composition, uses upstream workspace chrome, and exposes management status as a dense toolbar strip. Settings and Welcome are not available as Orbit-native routes. These are `VISUAL_REVISION_REQUIRED`, not hidden or fabricated capabilities.
- Implemented a scoped UI-004 correction in `agent_ui/src/agent_panel.rs`. The existing Orbit conversation view now has an Orbit Agent Workspace header, real Ask/Agent/Plan/Queue mode controls, compact runtime model controls, removable context chips and an elevated composer surface. No new runtime, editor, persistence or provider path was added.
- Verification passed. Agent UI current-source regression `618/618`, 0 failed, 0 ignored in 156.18s. Pinned debug build from `native/` with Rust 1.100.0 MSVC, offline/locked `-j 1` passed in 2m52s. Targeted Clippy `-D warnings` passed in 19.49s. Fmt, Cargo check and `git diff --check` passed.
- Current artifact is `native/target/debug/orbit.exe`, 487111168 bytes, SHA-256 `c3e9f3ac05583dfc6d475258e6351e190ffdd7be6b3d3cf8116eb0f49436c263`. It was not launched after this batch because Computer Use reported an Esc-stopped session and prohibited further UI automation in this turn. Therefore the batch classification is `BUILT_NOT_VISUALLY_VERIFIED`, not accepted.
- Next approved order remains UI-003 shell composition, UI-004 native Agent workspace and composer follow-up, UI-005 Settings/Provider Manager, UI-006 token/editor adaptation and UI-007 visual QA. Owner visual approval is required before any materially different shell layout is kept.

## ORBIT-FINAL-PRODUCT-ACCELERATION - CONTROL CENTER CHECKPOINT - 2026-12-26

- **Status:** `IMPLEMENTED_UNVERIFIED` for local deterministic Control Center integration. Production release remains `HOLD`.
- Added `orbit_agent::ControlCenterServer`, a loopback-only HTTP server that reuses the shared `GpuiRuntimeClient` snapshot. It binds only to `127.0.0.1`, uses a one-time native login code, HttpOnly SameSite session cookie, in-memory CSRF token, exact Host/Origin checks, bounded request/body sizes and restrictive response headers.
- Added the native `Control Center` entry point beside Orbit management. It opens the default browser without putting the login code in the URL. The page exposes actual provider/model/session/routing/observatory/security/Skills-MCP state, search and verified-free filtering. Configure, test and discovery controls remain visibly disabled until an authorized provider grant and discovery contract exist.
- Credential material is not read from Claude Code, Zed or FCC. No credentials, tokens, prompts, workspace paths or secret-like values are exported in the snapshot. Windows CNG is used for session entropy when available, with an existing hash fallback.
- Verification: `cargo test --offline --locked -j 1 -p orbit_agent --lib -- --test-threads=2` = **78/78 PASS**; Control Center boundary subset = **3/3 PASS**; fmt check, `cargo check -p orbit_agent -p agent_ui --lib`, Clippy `-D warnings` and `git diff --check` PASS.
- Native debug build from `native/` exit `0` in 4m00s. Artifact `native/target/debug/orbit.exe`, 487320064 bytes, SHA-256 `733f6e201c4c6e532494f286f905ac6fb5248a2a25b3e892d89133db59bfe00`.
- Browser interaction, screenshots, live provider discovery/inference, actual native Control Center launch and visual acceptance remain `NOT_VERIFIED`. Computer Use had been stopped by physical Escape, so no unsupported visual PASS is claimed.
- Correction: the intended reference is the public repository [alishahryar1/free-claude-code](https://github.com/alishahryar1/free-claude-code), not the locally installed Claude Code CLI. The repository was verified at main commit `af6c37014a7f330319cfb4281b352e55a1ac0bfb` using read-only `git ls-remote` and a temporary read-only staging checkout outside the Orbit workspace; no FCC credentials or sessions were accessed.
- Repository findings: FCC is a Python 3.14.10 FastAPI/uvicorn local proxy with an Admin UI, provider/model catalog, API-key editing, model discovery, model-tier/fallback routing, four wire APIs and streaming/response transformation. Source inspection confirmed `api/app.py`, `api/admin_security.py`, `config/admin/credentials.py`, `application/routing.py`, `application/model_fallback/runner.py` and the API handlers. Its README explicitly says free-tier availability and limits remain controlled by each provider.
- License boundary: the repository and `pyproject.toml` declare `AGPL-3.0-only`. No FCC source, UI assets or dependency was copied into Orbit; only architecture patterns were compared. Direct source reuse would require a separate license/legal decision and is outside the current Rust/GPUI scope.
- Orbit reconciliation: the existing native Rust/GPUI provider adapters, durable worker, routing, streaming and Control Center remain valid and do not need replacement. Orbit's loopback-only Control Center, one-time code, CSRF/session boundary and credential-free runtime snapshot are an independent stricter local-first implementation, not an FCC integration. The current gaps remain authorized provider grant/discovery/live inference, browser/native Control Center verification and visual acceptance.
- The earlier conclusion based on the local CLI was incorrect and is superseded. `rg` found no source implementation dependent on that conclusion; no revert or deletion was performed. Continue with the existing provider-closure and UI acceptance gates without importing FCC's Python proxy or hosted-service assumptions.
- Next order: owner visual review of native shell, then local browser/Playwright acceptance of Control Center, followed by credential-authorized provider discovery only if a verified zero-cost grant is supplied. No release, package, commit, push or PROJECT_CLOSED claim.

## ORBIT-CLEANUP-001 — SOURCE CLEANUP & PRODUCT OPTIMIZATION — 2026-12-26

- **Scope:** read-only cleanup audit ran in parallel with the UI, Control Center and provider workstreams. Existing uncommitted source, native target directories, Cargo registry/cache and acceptance artifacts were preserved. No destructive cleanup, dependency update, release build or Windows change was performed.
- **Source result:** targeted reference scan, Cargo metadata and current Clippy found no proven Orbit dead code, unreachable path, unused direct dependency, duplicate runtime registration or removable feature flag. `orbit_agent`, `orbit_cli` and `orbit_store` direct dependencies are referenced by source or required by the Windows target boundary. No source refactor is justified by current evidence.
- **Kept intentionally:** Zed/GPUI/editor/workspace components remain the native foundation; compatibility strings and platform-specific code cannot be removed merely because they are not Orbit-facing. CLI `println!`/`eprintln!` and fixture output are explicit user/test output, not production debug logging.
- **Artifacts:** `artifacts/visual-qa/native-2026-12-26` contains 9 PNGs, 827,673 bytes total, and is retained as visual evidence. `prototype/` contains 29 files, 598,175 bytes, and remains the approved Monolith/UI reference. `native/target` and Cargo caches were not scanned destructively or deleted.
- **Documentation candidates:** `docs/reports` has 23 files and `docs/archive/reports` has 22; 22 names overlap, but several differ in content. Identical or superseded report candidates are **OWNER_APPROVAL_REQUIRED**; none was deleted or moved.
- **Performance:** no cleanup bottleneck with a valid before/after baseline was found. Existing timing samples remain historical and no performance improvement is claimed. Control Center uses one loopback listener thread and request-driven snapshots; no polling or new allocation path was changed.
- **Verification:** pinned Clippy `--offline --locked --no-deps -p orbit_agent -p orbit_cli -p orbit_store --all-targets -- -D warnings` PASS (2m19s); `cargo fmt --all -- --check` PASS; `git diff --check` PASS. Existing 190/190 Orbit and 618/618 agent_ui evidence remains valid and was not rerun because source was not changed by cleanup.
- **Disposition:** safe cleanup changes applied: none. Remaining owner decisions are report consolidation/deletion and any visual artifact retention policy. FINAL SPRINT UI/Control Center/provider work continues; release remains HOLD.

## ORBIT-FINAL-PRODUCT-SPRINT — 2026-12-27

- ORBIT-PROVIDER-ONBOARDING-001 — Shared worker exposes the same profile-scoped manager to CLI and GPUI. Groq/OpenRouter credentials use separate Windows Generic targets ending in `:api-key`. On explicit confirmation, test/discovery sends a bounded HTTPS model-list GET with redirects disabled. Listings do not establish authentication, quota, cost or dispatch rights. No FCC code or assets imported.
- The existing live grant remains supported. A trusted issuer can instead provide `orbit.provider-evidence.v1` with a separate key fingerprint and verified quota through the previous durable request. Explicit dispatch binds the next durable ID, model, evidence fingerprint and submitted payload internally. No browser-supplied eligibility, automatic paid fallback or manual prompt hashing. No trusted live evidence supplied. `LIVE_NOT_VERIFIED`.
- ORBIT-CONTROL-CENTER-002 — Replaced predictable entropy fallback with fail-closed system randomness. Exact host/origin, limited attempts, single-use code, session TTL, HttpOnly cookie plus in-memory CSRF, ordered mutations, CSP and request limits enforced. Each native reopen invalidates the old listener. The browser uses shared session preferences, metadata-only snapshots and explicit key actions.
- Pinned offline locked test from native, `-p orbit_agent --lib control_center::tests -- --test-threads=2 --nocapture` with browser fixture enabled, exit 0, 6/6 including Playwright Chromium at 1320 and 360 px. Fixed Windows oversized request handling and valid session ID 0 selection. Wrong code, replay, origin, missing CSRF, save/update/discover/remove, search, filter, selection, lock and no secret echo checked with a synthetic vault/HTTP fixture. Screenshots in `artifacts/visual-qa/control-center-qa-03`. Earlier QA directories record interrupted checks. Native launch, Windows vault roundtrip, integrated regression and owner review pending. Release HOLD.

## 2026-12-27 — Tài liệu và quy trình đóng góp

- Thêm README tiếng Anh và tiếng Việt, hướng dẫn build riêng cho IDE và CLI, quy trình báo lỗi bảo mật, mẫu issue, mẫu PR và GitHub Actions cho ba crate lõi. DEC-018 ghi nhận phạm vi mã nguồn công khai. `LICENSE` trùng từng byte với `native/LICENSE-GPL`.
- Windows x64, Rust 1.100.0 MSVC, `pwsh -NoProfile -File ./scripts/check-core.ps1 -Offline` từ gốc repo, exit 0. rustfmt, Clippy với `-D warnings` và 37/37 test đạt (6 core, 17 models, 14 tasks). YAML và cú pháp hai script JavaScript đã kiểm tra cục bộ. Kết quả runner được ghi riêng trong [GitHub Actions](https://github.com/bphau121020/orbit-ide/actions/workflows/core.yml).
- Tại `native/`, `cargo +1.100.0-x86_64-pc-windows-msvc build --locked --offline -p orbit_cli --bin orbit --target-dir target/orbit-cli-dev -j 1` exit 0. CLI disposable với dữ liệu thử, `status → chat → /mode plan → prompt → /history → /exit → sessions` lưu và đọc lại 1 phiên, 1 lượt, 0 model. Chưa xác minh suy luận trực tuyến hay nghiệm thu giao diện cuối. Release HOLD.
