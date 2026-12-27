# VERIFICATION_DEBT — ARCH-001

## 2026-12-26 — Mandatory verification debt · RELEASE_BLOCKED

Current disposition for the items below. Earlier checkpoints retain their original scope. Sources are docs/STATUS.md (FINAL SPRINT and RELEASE_BLOCKED), BUILD_VERIFICATION_QUEUE.md (Debug clients) and existing native/target logs. Both on-disk debug SHA-256 values match STATUS (IDE 9aeec5c6, CLI d8785a4d). Hashes identify artifacts only.

| Gate | Evidence and remaining acceptance |
|---|---|
| Regression · CLOSED_FOR_SCOPE | finalui26.log recorded 614/618. focus26.log confirms 4/4 fixes and verifiedui26.log confirms 618/618 with zero ignored. lastreg26.log totals 188 across six packages, including MCP. clifixresult26.log confirms CLI 3/3. This resolves the earlier suite hang for that run only. |
| M05 provider · BLOCKED | Owner has no verified live configuration. Default clients have no live models. Require approved credential reference, verified terms, fresh free eligibility and quota, trusted startup discovery and an authorized synthetic prompt through production dispatch. Offline Groq/OpenRouter results cover simulation only. |
| MCP and commands · LIMITED | IsolatedLocal echo, explicit approvals, denial, refusal of piped approval and journal restart without replay are recorded for the CLI. External transport and live execution remain NOT_RUN under policy. Autonomous commands remain unavailable. No OS containment claim. |
| M06 native and CLI · OPEN | Disposable IDE restored conversation, context, model and Review, rejected concurrent CLI and exited cleanly. Prior debug runs exercised streaming, approvals, cancellation and restart. Verify the complete current-client workflow including attachments, incremental output, task/tool timeline, approval, cancellation, conflicts and recovery. Full CLI scenario matrix remains open. |
| M06 Review · OPEN | T03/T06/T09 retain GPUI coverage. Earlier executables exercised navigation, Accept, Reject, Undo and dirty conflict. Current IDE restored Review only. Verify fresh reversals on the identified build with validated preimages, preserved user edits, User/Accepted audit attribution, disk and restart without replay. Keep invalid historical export excluded. Rename/delete presentation remains unavailable. |
| M07 performance · OPEN | Debug IDE sample and pre-fix CLI timings are observations only. Repeat representative workloads with identified artifacts and evaluate against acceptance criteria. |
| M08 mandatory debt · OPEN | Reconciliation alone cannot close outstanding native UX, diagnostics navigation, startup safety and runtime integration checks. Retain unverified symlink, Git helper/hook, explicit LSP and subprocess boundaries. |
| M09–M10 consolidated acceptance · OPEN | Final security review, QA and end-to-end acceptance require evidence across the intended clients and configuration. Scoped regression and debug smoke cover only the paths above. |
| M11–M12 · NOT_RUN / OPEN | Release build and packaging have not started. Release acceptance and final handoff remain pending prerequisite evidence. |

## ORBIT-PRE-RELEASE-001 — 2026-12-14

- **PASS, scoped:** shared runtime Skills configuration/activation and MCP read-model state compile and are covered by the existing 169-test regression plus 23 Skills/MCP fixtures. Unsupported CLI slash input is explicitly fail-closed in a real debug CLI probe.
- **PASS, native debug:** pinned offline locked `zed --bin orbit` build exit 0 in 39m09s; one disposable-profile startup observed a window and clean exit 0. Artifact hash is recorded in `docs/STATUS.md`; this is not release acceptance.
- **OPEN:** the focused `agent_ui` test `message_editor::tests::test_context_completion_provider_mentions` again exceeded 120 seconds and was stopped. Full `agent_ui` regression is therefore not PASS.
- **OPEN:** native diff/diagnostics/review workflow, live provider/MCP transport, complete CLI approval/streaming/recovery/conflict matrix, and release/package verification remain unverified. No OS process/network sandbox claim is permitted.

## SKILLS-MCP-001 + CLI-001 — 2026-12-14

- **PASS, scoped:** `SkillRegistry` rejects relative/reparse roots, malformed frontmatter and oversized files; discovery/identity/explicit activation/duplicate identity/untrusted context/aggregate budget are covered by 8 fixtures. It does not execute skill scripts or install/download anything.
- **PASS, scoped:** MCP registry validates typed stdio config and secret env names, requires explicit connect/tool approval, consumes pinned initialize/tools schemas, rejects invalid required inputs/collisions, bounds output and preserves `OutcomeUnknown`. 15 fixtures pass. Policy currently returns `Disabled`; live transport and durable MCP intent storage are not claimed.
- **PASS, scoped:** standalone CLI compiles from the shared worker/store path and `--help`/`--version` pass. **OPEN:** end-to-end CLI interactive approval, streaming, Ctrl+C/EOF, command proposal display, recovery, two-client conflict and 23-scenario integration matrix are not complete.
- **PASS:** consolidated exact command produced **169 passed, 0 failed**; changed crates fmt/check/Clippy `-D warnings` pass. The pre-existing bounded `agent_ui` context-completion hang remains open; no release build or GUI launch.

## RECOVERY + COMMAND + NATIVE REVIEW — 2026-12-13

- **PASS, scoped:** Windows named-mutex ownership is exclusive across isolated processes; unexpected fixture exit allows generation 2 takeover, active duplicate is rejected, and generation 1 validation fails. Orderly worker shutdown still releases cleanly.
- **PASS, scoped:** checkpoint payload v1 round-trips typed metadata through close/reopen, including action lists, progress, references, budget and recovery safety; invalid version/identity/missing action references fail closed. No uncertain side effect replay.
- **PASS, scoped:** explicit user-controlled command path validates typed executable/argv/cwd/env boundaries, permission and durable journal, timeout and bounded output. Autonomous Agent command execution remains unavailable because no OS sandbox/containment exists.
- **PASS, scoped:** GPUI Manage consumes actual durable change records and displays file/origin/disposition state. **OPEN:** native changed-files counts, unified/side-by-side diff, hunk navigation and review actions are not connected to a verified native diff artifact.
- **Verification:** 145 consolidated Orbit tests PASS; orbit_agent 37/37, orbit_store 7/7, bridge 1/1; Clippy/fmt/check/diff PASS. Targeted management UI test did not complete within bounded execution; prior context-completion hang remains open. Historical 138 is unreproducible; current inventory is 145.

## STORE-002-FIX + REVIEW-002 — 2026-12-13

- **PASS, scoped:** `AiGateway::dispatch` uses `DispatchAuthorizer` after identity/routing/quota validation and before `ProviderAdapter::start`; `OrbitStore::authorize_dispatch` commits request, network attempt, reservation and initial lifecycle in one savepoint, followed by a committed dispatch-boundary marker.
- **PASS, scoped:** deterministic rejecting-authorizer fixture observed zero provider calls; a real provider fixture observed `DispatchBoundaryEntered` before transport. External transport remains inherently non-atomic with SQLite; post-boundary uncertainty stays unresolved and non-replayable.
- **PASS, scoped:** durable change attribution and review disposition restore through close/reopen; existing native create/edit/patch, revision conflict, journal intent and safe undo paths remain verified. Unsupported delete/rename undo and no native diff UI are not silently enabled.
- **PASS, scoped:** consolidated run is `142 passed, 0 failed`; gateway `12/12`, store `5/5`, runtime lib `35/35`, native GPUI bridge `1/1`, protocol `1/1`, Clippy/fmt/check/diff PASS.
- **OPEN / BLOCKED:** ownership is exclusive and worker-bound with orderly release, but safe process-exit takeover needs OS-backed liveness/generation proof; current code fails closed rather than taking over an unproven stale owner.
- **OPEN / BLOCKED:** checkpoint storage currently preserves bounded reference/state payloads, not a complete typed `CheckpointMetadata` restoration with all context references/revisions and unresolved action validation.
- **OPEN:** native changed-files/unified-diff/hunk review surface is not connected; no visual/runtime PASS is claimed. `message_editor::tests::test_context_completion_provider_mentions` still exceeded 60 seconds in the prior bounded full-suite run.
- **Inventory:** historical `138` remains unreproducible; authoritative pre-STORE run was `137`, STORE-002 added four tests and this fix added one, yielding current `142`. No test was intentionally removed or weakened.

## STORE-002 — 2026-12-13

- **PASS, scoped:** schema v2 migration is additive and versioned; fresh initialization, repeated open/close, savepoint rollback, corruption fail-closed, bounded redaction, idempotent usage insert and ownership release/reacquire are covered by `orbit_store` 5/5.
- **PASS, scoped:** provider-fixture runtime dispatch persists request/network/lifecycle/usage/quota/checkpoint state and restores a completed request after close/reopen; `orbit_agent` lib is 35/35. Review change records are persisted and restored by the runtime.
- **PASS, scoped:** worker ownership is acquired before the runtime thread starts and released on orderly shutdown; duplicate active ownership is rejected. This is not yet stale process-exit recovery or a cross-process kill/reacquire proof.
- **OPEN:** gateway allocates the request identity and starts the provider before the corresponding request row is written. Integrity preflight prevents known-bad stores from dispatching, but strict crash-atomic durable intent before network start still requires a gateway prepare/commit boundary.
- **OPEN:** checkpoint payload restoration is currently reference/state scoped, not a full typed `CheckpointMetadata` ledger restore; quota evidence and review UI remain partial. Native bridge 1/1 and protocol 1/1 remain PASS.
- **OPEN:** full `agent_ui --lib` is still not PASS because `message_editor::tests::test_context_completion_provider_mentions` exceeded 60 seconds in the prior bounded run. No unsupported bridge operation or OS sandbox claim was added.
- **Inventory:** historical EDITOR-BRIDGE label `138` is not reproducible; the immediately preceding authoritative consolidated run was `137` with no source test deletion identified. STORE-002 adds four tests, producing current `141`.

## EDITOR-BRIDGE-001-FIX — 2026-12-13

- **PASS, scoped:** `dev_repo_root` resolves the nested `native` workspace for development asset lookup; util root and embed probes passed `2/2`.
- **PASS, scoped:** the real `AgentPanel` GPUI path passed `1/1` for native read, edit/save, stale revision rejection, patch/save and create; the coordinator protocol passed `1/1`. The GPUI-owned sender keepalive prevents worker-thread channel close from waking the test scheduler.
- **PASS, scoped:** Orbit regression command produced `137 passed, 0 failed`; targeted Clippy `-D warnings`, fmt, `cargo check --bin orbit`, scoped diff check and unchanged lock hash passed.
- **OPEN:** the full `agent_ui --lib` run was stopped after `message_editor::tests::test_context_completion_provider_mentions` exceeded 60 seconds. This suite blocker is not claimed as a bridge failure, but full UI regression remains unverified.
- **OPEN:** rename/delete/list/search/command operations are explicitly unavailable at the production bridge boundary; durable STORE-002 request/checkpoint/quota/review records, native runtime/first-launch verification and release build remain deferred. No OS sandbox or network-isolation claim is permitted.

## EDITOR-BRIDGE-001 — 2026-12-13

- **PASS, scoped:** production coordinator registration, runtime routing, native Project/Worktree/Buffer operation implementation, durable-intent gate, dirty/external/revision conflict rejection and coordinator channel protocol test.
- **PASS, scoped:** 138 pinned offline Orbit tests, coordinator test 1/1, fmt, Clippy `-D warnings` for changed crates and `cargo check --bin orbit`; Cargo.lock remains unchanged at SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- **BLOCKED:** full GPUI end-to-end buffer fixture cannot initialize existing settings/theme assets because dev lookup requests `settings/default_semantic_token_rules.json` from the outer repository root while the asset is under `native/assets`; this is harness evidence, not a bridge PASS.
- **OPEN:** rename/delete/list/search/command bridge operations, durable STORE-002 request/checkpoint/quota/review records, full agent_ui runtime suite, native application runtime, live LSP/Git/subprocess observation and release build. No OS-level sandbox or network-isolation claim is permitted.

## CORE-CLOSURE-001 — 2026-12-13

- **PASS, scoped:** dispatch policy/revalidation, zero-cost lock, bounded reservations, cancellation/replay guards, task-turn attribution, Agent command fail-closed behavior and persisted journal restore are covered by source and targeted tests.
- **PASS, scoped:** process interruption fixture exits `17`; reopened store contains one `Started` journal and the runtime does not enqueue/replay the unresolved task. Review evidence captures original/resulting revisions and safe undo rejects revision conflicts.
- **SUPERSEDED, scoped:** the production native coordinator is now registered; the remaining bridge and runtime debts are recorded in EDITOR-BRIDGE-001 above.
- **OPEN:** request lifecycle, checkpoint, quota reservation and review disposition are not durable first-class store records; restart recovery is journal/task scoped only. Deleted/renamed review undo and full Git review workflow need additional fixtures.
- **OPEN:** full `agent_ui` runtime suite (615 discovered; focused management test PASS), native application runtime, live LSP/Git/subprocess observation and release build remain unverified. No OS-level sandbox or network isolation claim is permitted.

## MONOLITH-NATIVE-002 — 2026-12-12

- Source and compile evidence covers the native management surface and its typed transformations; it does not establish visual/runtime PASS because no executable was launched.
- Implemented navigation is local to the existing AgentPanel and preserves the shared shell. Live route focus restoration, workspace persistence and cross-panel navigation remain runtime debt.
- Model/task/observatory/permission views have explicit unavailable states until AGENT-RUNTIME-001 supplies bounded event/store snapshots. Provider records are policy-rejected or unverified, never inferred as configured or available.
- Remaining debt: event-driven subscriptions, real registry/task/gateway ownership, provider configuration adapter, permission audit feed, first launch, symlink probe and release verification.

## MONOLITH-NATIVE-001 — 2026-12-12

- Native Agent Workspace mode bar and typed Orbit read-model boundary are source-verified and compile-verified; this is not runtime acceptance.
- `AgentPanel` still uses the inherited Zed conversation/terminal surfaces. Orbit task/model/request/recovery stores are not connected to a live event bridge yet; `Option` states are intentionally rendered as unavailable/not connected.
- Remaining debt: route-level Monolith views, lifecycle/session persistence, actual queue/model observatory updates, provider/permission actions, first-launch observation, symlink privilege probe and release artifact verification.
- No unsupported PASS claim is made for provider execution, runtime subprocess behavior, full navigation, startup or native release.

## CORE-002-NATIVE — 2026-12-12

- Native IDE conventional capabilities are classified `INHERIT` from pinned Zed/GPUI and are not runtime PASS until an executable can be safely verified.
- Orbit-specific adaptation verified: system window tab grouping now uses `paths::APP_NAME_LOWERCASE`; profile/data identity and Startup Safety remain preserved.
- Remaining debt: Orbit native shell/read-model/event bridge, real filesystem/editor/terminal/Git/LSP acceptance, symlink privilege probe, first launch and production release remain deferred. Existing 109-test evidence is unchanged.

## M0-HOME-003-FINAL-BUILD — Gate 1 recheck — 2026-12-12

- Resource gate remains `BLOCKED`: 5.50 GiB available RAM and 12.33 GiB commit headroom versus provisional 8/24 GiB targets; C: 81.20 GiB and D: 121.85 GiB pass disk targets.
- Pagefile evidence changed to `AutomaticManagedPagefile=False`, C: allocation 9,728 MiB, current/peak 16 MiB; WMI/registry maximum is `0`, so pagefile growth capacity is not verified.
- WSL/Docker is stopped and no `vmmemWSL` process was observed. The exact release command remains queued; no build retry is authorized by this measurement.

## M0-HOME-003-RESOURCE-RECHECK — 2026-12-12

- Read-only sample: RAM available 3.36 GiB (3.36–3.95 GiB observed), commit 24.21/27.74 GiB, remaining commit headroom 3.53 GiB.
- Pagefile is `C:\pagefile.sys`, 12,614 MiB allocated and 2,287 MiB used; automatic management is enabled with no fixed maximum reported. C: has 80.97 GiB free and D: 121.87 GiB free.
- `vmmemWSL`/Docker Desktop remains the largest private consumer at about 5.4 GiB. Cargo target/cache/TEMP locations were inspected; no cleanup or configuration change occurred.
- Resource readiness remains `BLOCKED`; the conservative RAM/commit targets are not met and the previous LLVM codegen failure is still relevant. No native build should start without Owner approval.

## M0-HOME-003-SAFETY-CLOSURE — 2026-12-12

| Boundary | Current evidence | Result / remaining debt |
|---|---|---|
| HTTP/outbound | Shared `BlockedHttpClient`; offline repeated-denial fixture; startup policy gates | PASS for startup default; no OS/network sandbox claim |
| Subprocess/extension | Restore, agent, extension capability and auto-install/update gates; source trace | PASS for automatic app-controlled paths; explicit user terminal and runtime E2E deferred |
| LSP/package manager | Automatic LSP gate; Node/npm download and command gates; local fixture path retained for explicit activation | PASS for automatic startup; explicit LSP/provider behavior remains runtime debt |
| Git helper/remote | GitHub SSH remote and Git credential helper inspected; push/pull/fetch/GitClone fail closed; synthetic local status with mock helper PASS | PASS for Orbit application paths; hooks/submodules/helper runtime observation deferred |
| Windows paths | Existing path tests plus actual junction `ReparsePoint` probe; traversal/alias/collision/Zed-root checks PASS | Junction PASS; symlink creation BLOCKED by missing Administrator privilege |
| IPC/profile | Profile-key unit test; synthetic mutex and named-pipe names distinct and Orbit-only | PASS for namespace derivation; CLI-to-IDE E2E and fail-closed runtime handshake deferred |
| Startup settings/extension activation | Restore suppressed; extension index/watch/auto-install/update suppressed; no executable launched | Source/fixture evidence only; first-launch observation remains gated |

Resource readiness is `BLOCKED_RESOURCE`: 4.41 GiB free RAM, commit 25.99/29.79 GiB, C: 6.56 GiB free. The proposed release retry remains Owner-approved upstream profile, D: target, Rust 1.100.0 MSVC, x64 DevCmd and `-j 1`.

## M0-HOME-003-RESOURCE-FIX — 2026-12-12 — BLOCKED_FIRST_LAUNCH

Bảng này thay thế kết luận CLOSED trước đó cho các ranh giới khởi động. Đường dẫn tính từ native/crates. Test policy chỉ xác minh giá trị mặc định. Các dòng ghi “đọc mã” chưa có test tích hợp. Không có quyền mạng dùng chung hay cơ chế cấp phép mạng một lần trong phần triển khai này.

| Ranh giới | Điểm vào và chặn hiện tại | Bằng chứng và phần còn thiếu |
|---|---|---|
| HTTP | zed/main → BlockedHttpClient::send → Client::production dùng lại client của GPUI | orbit_offline PASS với 3 lần từ chối ngay, kể cả localhost. Chưa bao phủ client tự tạo. |
| WebSocket | client::connect_to_cloud và establish_websocket_connection kiểm tra cloud/collaboration trước transport | Test policy và đọc mã. Chưa bao phủ WebSocket của provider khác. |
| SSH | handle_open_request và remote_client::connect từ chối remote | Đọc mã. Cần test cả kết nối lại và helper SSH trước connect. |
| Git remote | handle_open_request chặn GitClone. repository::push/pull/fetch trả lỗi trước lệnh Git | Đọc mã. Clone ngoài URL, helper, hook và submodule chưa kiểm chứng. |
| Tiến trình con | restorable_workspace_locations trả None trước đọc thiết lập. Copilot::start_copilot và AgentServerStore::get_external_agent bị chặn | Đọc mã. Cần kiểm tra AgentServer::connect, toolchain discovery, tác vụ dự án và CLI mở project. Terminal do người dùng tự chạy nằm ngoài phạm vi. |
| Extension | ExtensionStore::new bỏ index ban đầu, rebuild tự động, watcher và auto-install/update | Đọc mã. Cần kiểm tra reload trực tiếp, WASM host và khả năng dùng extension cài sẵn thủ công. |
| LSP | can_start_language_server từ chối chế độ Automatic trước override | Đọc mã. Explicit đi qua get_or_insert_language_server, cần kiểm chứng nguồn yêu cầu, adapter và download ngoài HTTP. |
| Package manager | NodeRuntime::instance chặn tải Node. run_npm_subcommand, npm_command và truy vấn version online từ chối | Đọc mã. Chưa bao phủ npm trực tiếp, npx và package manager khác. |
| MCP | ContextServerConfiguration::from_settings và ContextServer::start chặn trước khởi tạo client | Test policy và đọc mã. Cần test transport tùy chỉnh và MCP do ACP khởi tạo. |
| Crash | main chặn handler tự động. upload_previous_minidumps và upload_minidump chặn cả dump cũ và remote | Test policy và đọc mã. Chưa test lưu cục bộ, cờ helper CLI. |
| Telemetry | flush_events_inner từ chối upload sau ghi log, reliability chặn upload_build_timings tự động | Test policy và đọc mã. Cần quan sát hàng đợi và các uploader độc lập. |
| Auto-update | main bỏ auto_update::init | Test policy và đọc mã. Cần kiểm tra auto_update_ui và các hành động trực tiếp. |
| Tài khoản/cloud/collaboration | main bỏ authenticate, Client::sign_in chặn trước đọc credential, chặn socket như trên | Test policy và đọc mã. Chưa kiểm chứng tất cả deep link, OAuth và provider trực tiếp. |
| Dev container | main bỏ init, handle_open_request và handle_cli_request từ chối dev container/WSL | Đọc mã. Cần test CLI và đường mở trực tiếp từ recent projects. |

Profile Windows dùng thư mục con theo kênh và SHA-256 của đường dẫn cho IPC/keychain. Chưa xác minh junction thực, thay đổi sau kiểm tra, khóa ngoài provider, hay đối tác bắt tay IPC. Chưa xác minh end-to-end settings, CLI, khôi phục, approval, hoạt động ngoại tuyến và cold start. Không có sandbox mạng cấp hệ điều hành. Giữ chặn first launch đến khi đóng các lỗ hổng khởi động và kiểm tra artifact. Quan sát runtime dành cho M0-HOME-004.

## M0-HOME-003 — 2026-12-12

| Debt | Evidence | Status | Required follow-up |
| :--- | :--- | :--- | :--- |
| Identity/path/credential/IPC safety | Targeted source review, check, tests and clippy | CLOSED for this slice | Runtime observation remains gated |
| ConPTY packaging | Official package present; `tar` extraction/copy succeeds in debug target | CLOSED for extraction path | Confirm release output after successful build |
| Native release artifact | LLVM allocation failure under upstream release profile and `-j 1` | BLOCKED_RESOURCE | Choose an owner-approved memory-safe build configuration before retry |
| First launch/runtime isolation | No executable launched by task boundary | DEFERRED | Separate first-launch gate with outbound/filesystem/process observation |

The release retry must preserve Rust 1.100.0 MSVC, x64 DevCmd, D: artifact placement, `--locked`, upstream feature set and Spectre checks; do not repeat the full build without resolving the memory constraint.

## M0-HOME-002 — 2026-12-12

| Hạng mục | Bằng chứng | Trạng thái | Acceptance còn thiếu |
| :--- | :--- | :--- | :--- |
| Native readiness | MSVC/Spectre/CMake/Ninja probes, strict fixture, C++ link | PASS | Không còn blocker toolchain |
| Native baseline build | Exact pinned `zed` release command, exit `0`, `159m 16s` | PASS | Không cần rerun build |
| Artifact verification | PE x64/Windows GUI; size `269,972,480`; SHA-256 đã ghi trong STATUS | PASS | Không launch trong task này |
| Packaging/startup | Build warning: thiếu `conpty.dll` và `OpenConsole.exe` khi copy | DEFERRED_M0-HOME-003 | Xác minh output/package và startup safety trước first launch |
| Source/lock integrity | Cargo.lock SHA-256 unchanged; diff check PASS | PASS | Không còn debt integrity |

## M0-HOME-001-SPECTRE-FIX — 2026-12-12

| Hạng mục | Bằng chứng | Trạng thái | Acceptance còn thiếu |
| :--- | :--- | :--- | :--- |
| DevCmd/toolset discovery | `VCToolsInstallDir=...\14.44.35207`, `LIB` x64 đúng | PASS | Không còn debt discovery |
| CMake/Ninja | CMake 3.31.6-msvc6, Ninja 1.12.1; fixture PASS | PASS | Không còn debt CMake probe |
| Spectre payload | `lib\spectre\x64` absent; strict crate fixture FAIL | BLOCKED_OWNER_UAC | Exact 14.44 Spectre component phải được cài elevated |
| Native baseline build | Chưa chạy theo task boundary | DEFERRED | Spectre fixture PASS trước khi chạy M0-HOME-002 |

Root cause is classified as incomplete/version-mismatched Visual Studio component payload, not a discovery workaround. No incompatible library copy or safety-check bypass is permitted.

## M0-HOME-001-FINAL reconciliation — 2026-12-12

### Closed by actual evidence

- CMake/Ninja readiness: `cmake 3.31.6-msvc6`, `ninja 1.12.1`; x64 CMake configure/build fixture passed with MSVC 19.44.35230.
- MSVC/SDK utility readiness: `cl`, `link`, `lib`, `rc`, `mt` resolved and executed from `VsDevCmd.bat -arch=x64 -host_arch=x64`.
- Resource and artifact placement audit completed; native target and temporary outputs are on D: within workspace-scoped paths.
- Source/Cargo.lock integrity rechecked; expected lock SHA-256 unchanged.

### Remaining blocker

- Spectre readiness is not closed: `vswhere` reports the component, but `lib\spectre\x64` is absent and `msvc_spectre_libs` 0.1.3 strict fixture fails. Owner must repair/reinstall the exact Spectre-mitigated library payload before native readiness can be PASS.

### Deferred next gate

- M0-HOME-002 may run only after the Spectre fixture passes. Proposed command is the pinned `zed` release build for `x86_64-pc-windows-msvc` with `--locked -j 1`; expected artifact is `native/target/x86_64-pc-windows-msvc/release/zed.exe`.

## HOME-MODE-001 reconciliation — 2026-12-12

### Closed by actual evidence

- Source reconciliation against `HOME-HANDOFF-001`: four Orbit crates, scoped modules/tests and manifest hashes present; `Cargo.lock` hash unchanged.
- M0 Rust/MSVC domain gate: metadata, check, test, fmt check and clippy pass on pinned MSVC Rust 1.100.0 with 2 jobs.
- Current deferred domain modules: context budgeting/reconstruction, gateway lifecycle/reservation/stream/cancellation, tool permission/approval safety and cross-crate recovery integration have 99 passing tests across the four crates.
- Initial fmt and clippy findings were fixed in scope and rerun; no tests were removed or weakened.

### Still open

- Native baseline prerequisite: CMake and MSVC Spectre libraries remain uninstalled; VS Installer requires elevated owner action.
- Full Zed/Orbit application build, startup isolation, outbound safety, first launch, provider/runtime behavior and performance remain unverified by task boundary.
- Agent integration design debt remains: `AgentSessionDriver`, durable execution store, tool executor, GPUI event bridge, context-to-provider loop and approval restart generation are not implemented as production integration APIs.
- Prototype browser debt and native UI acceptance remain deferred; no editor dependency migration was introduced.

### Debt classification

| Debt group | Dependency | Current status | Acceptance evidence |
| :--- | :--- | :--- | :--- |
| Four Orbit domain modules/tests | Pinned Rust MSVC + VS DevCmd | CLOSED for this gate | MSVC metadata/check/test/fmt/clippy; 99 tests pass |
| Full native Zed/Orbit baseline | CMake + Spectre libraries + native build resources | BLOCKED_OWNER_ELEVATION | VS installer components present; full `cargo build` succeeds without prerequisite failure |
| Startup/local-first/outbound safety | Native executable | NOT_STARTED | First launch, filesystem namespace and outbound observation evidence |
| Durable store/restart recovery | Orbit persistence adapter and runtime integration | DESIGN/IMPLEMENTATION DEBT | Crash/restart harness, migration and single-active-task acceptance scenarios |
| Tool execution boundary | Tool executor, Windows/process/MCP adapters | DESIGN/IMPLEMENTATION DEBT | Permission revalidation at dispatch and actual side-effect boundary tests |
| Agent UI/GPUI bridge | Native UI integration APIs | DESIGN/IMPLEMENTATION DEBT | Native route/event/focus/a11y and stale-event tests |
| Prototype/browser debt | Localhost Playwright authorization and browser runtime | DEFERRED_HOME | Approved local browser QA with console/accessibility/responsive evidence |
| Provider/runtime/performance | Real provider policy and native executable | DEFERRED_HOME | Zero-cost authorized provider tests, startup/idle/latency measurements |

### Acceptance classification

`M0-HOME-001-FIX` is `PASS` for Rust/MSVC four-crate domain verification and `BLOCKED_OWNER_ELEVATION` for full native toolchain readiness. `HOME-MODE-001` is `PARTIAL`; the next task must resolve CMake/Spectre before any full native application build.

## AGENT-INTEGRATION-DESIGN-001 — 2026-12-11

### Implementation debt

- `AgentSessionDriver`, `ContextProvider`, `ModelRouter`, `DurableExecutionStore`, `ToolExecutor` và `UiEventSink` chưa tồn tại dưới dạng integration APIs.
- Chưa có context-to-provider streaming loop, GPUI event bridge, durable scheduler restore, approval restart generation hoặc tool execution adapter.
- `AiGateway` chưa gọi `ToolPermissionEngine`; permission dispatch integration và actual Windows/process/terminal/MCP boundary vẫn là HOME_MODE debt.

### Verification debt

- Chưa chạy 10 scenario: no-tool success; approved tool; denied/expired approval; rate-limit failover; no eligible zero-cost model; mandatory context overflow; cancellation; unknown tool reconciliation; crash/restart; duplicate/stale/capacity.
- Chưa xác minh transaction ordering, durable intent, single-active-task restart, context reconstruction, stream/tool lifecycle, GPUI/background handoff hoặc error propagation trên native runtime.
- Cargo/Rust/native runtime verification vẫn `DEFERRED_HOME`; design evidence không được ghi nhận là test PASS.

## UI-007 — 2026-12-11

### Implementation status

- Prototype-only conversation-first changes are in `prototype/js/{state,app,views-core}.js` and `prototype/styles/views.css`; no native Rust implementation.
- Synthetic-only scope: messages, tool activity, file changes, diffs, Git/history and remote state are labeled/projection data; no filesystem, Git, provider or tool execution.
- CLI/runtime architecture is design-only in `AGENT_RUNTIME_SPEC.md` and `AI_GATEWAY_SPEC.md`.

### Verification debt

- `node --check` covers 9 prototype JS files with 0 syntax failures.
- No dedicated prototype regression runner was found; browser interaction/visual/a11y verification remains `DEFERRED_HOME`.
- HOME_MODE must verify continuous follow-up history, mode switching/default Agent, resume/stop/retry, narrow composer, expandable tool activity, diff/editor actions, scoped Undo, origin classification, local Git/remote labels, EN/VI, reduced motion and draft persistence.

## UI-006 — 2026-12-11

### Implementation status

- Prototype-only changes: `views-core.js`, `enhancements.js`, `views.css`, `enhancements.css`; no native Rust changes, dependency changes or external assets.
- Owner asset evidence: `prototype/assets/orb/orb_robot.gif`; 8 state keys map locally to this asset, with CSS static fallback when animation is unavailable.

### Verification debt

- `node --check` covered 9 prototype JavaScript files: PASS, 0 syntax failures.
- No dedicated prototype Node regression runner/package was found in the targeted inventory; no browser/localhost verification was executed.
- HOME_MODE must verify composer overflow keyboard path, primary submit, tooltip collision, narrow widths, session/timeline/checkpoint interactions, EN/VI, reduced motion, Orb asset load/fallback and state transitions.

## HOME-HANDOFF-001 — 2026-12-11

### Implementation debt

- Owner phải reconcile source tree/provenance và generated/local material trước mọi HOME_MODE action; không tự động restore, transfer hoặc synchronize.
- M0-HOME-001-FIX, native baseline/startup safety/isolated first-launch boundaries và CORE-002/Agent integration chưa được thực thi ở checkout này.

### Verification debt

- Chưa chạy source reconciliation, domain compile/regression, prototype browser QA, M0-HOME-002/003/004 hoặc CORE-002/Agent Integration; các mục vẫn `DEFERRED_HOME`.
- Phải xác minh Cargo.lock/source hashes không đổi trước batch; xác minh không có credential/company data trong handoff scope; sau đó ghi kết quả từng gate, không suy ra PASS từ inventory.

## NATIVE-UI-MAPPING-001 — 2026-12-11

### Implementation debt

- Chưa có native route shell, Orbit read-model adapters, GPUI `UiEventSink`/event bridge, mode/layout store, notification projection hoặc Orb renderer.
- Chưa wire coordinator/scheduler/gateway/context/recovery vào native GPUI; permission, durable state và restart approval generation vẫn là integration debt.

### Verification debt

- HOME_MODE phải xác minh 9 route + 2 overlay + 4 mode; keyboard/focus, accessible names/non-color state, EN/VI, font scale, reduced motion, overflow và notification lifecycle.
- Phải xác minh GPUI giữ nguyên editor/terminal/project/Git/LSP, bounded snapshots, stale/duplicate event handling, no secret payload và no direct view execution.
- Mapping tĩnh không đóng verification debt; native compile/runtime/browser evidence vẫn `DEFERRED_HOME`.

## DOMAIN-REVIEW-001 — 2026-12-11

## DOMAIN-REVIEW-001-FIX — 2026-12-11

### Implementation status

- P0 context category/global budget defect and optimized usage synchronization: source fix prepared.
- P1 gateway reservation ordering, provider failure classification, duplicate dispatch and P2 bounded tracking: source fix prepared.
- ToolPermissionEngine dispatch integration, restart approval invalidation, durable reservation adapter and actual execution-boundary enforcement remain implementation debt for HOME_MODE.

### New pending regression tests

- Context: `mandatory_context_may_exceed_category_quota_within_global_budget`, `mandatory_context_still_rejects_global_budget_overflow`.
- Gateway: `provider_rejection_removes_request_and_reservation`, `provider_transport_preserves_unknown_reservation`, `dispatch_rejects_duplicate_and_capacity_before_provider_start`, `event_capacity_rejects_new_events_without_eviction`.
- Compilation, execution and existing suite regression remain `DEFERRED_HOME`; static review does not close any verification entry.

### Implementation debt

| Severity | Evidence | Finding | Required follow-up |
| :--- | :--- | :--- | :--- |
| High | `orbit_agent/src/context.rs:641-650` | Fixed in source: required context now bypasses category quota while remaining bounded by global budget; regression verification is pending. | Run `optimization_preserves_mandatory_context_and_tracks_savings`, `mandatory_context_may_exceed_category_quota_within_global_budget` and global overflow test. |
| High | `orbit_agent/src/tool_permissions.rs:188`, no references from `domain.rs`/`gateway.rs` | Permission revalidation is standalone; coordinator/gateway/provider dispatch does not enforce it. | Add one dispatch boundary integration and approval invalidation generation. |
| High | `orbit_agent/src/gateway.rs:220-244` | Provider side effect starts before reservation is inserted; a crash in the gap can lose reservation evidence. | Persist/record intent and reservation before dispatch in HOME_MODE integration. |
| Medium | `orbit_agent/src/tool_permissions.rs:201` vs `PERSISTENCE_SECURITY.md` local MCP policy | MCP is denied because `auto_update_enabled()` is false; that getter is not an MCP capability decision and conflicts with the documented local MCP allowance. | Add/use explicit policy capability before integration. |
| Medium | `orbit_agent/src/gateway.rs:132-134` | Requests, reservations and seen-event IDs are unbounded maps/sets with no retention or capacity. | Add bounded lifecycle/retention policy. |
| Medium | `orbit_agent/src/context.rs:653-662` | Optimized totals are updated, but `estimated_tokens`/`verified_tokens` are not recomputed for the optimized item set. | Reconcile usage fields and provider-reported usage at integration. |
| Low | `orbit_agent/src/tool_permissions.rs:58-84` | Workspace/target are opaque strings; Windows path/target validation is absent by design. | HOME_MODE execution-boundary adapter. |

### Verification debt and exact pending tests

- Historical baseline: 71 cross-crate tests were previously verified by REBUILD-004; this review does not rerun or re-promote that evidence.
- Context tests pending: `budget_reserves_output_and_safety_margin_without_truncation`, `budget_rejects_checked_arithmetic_overflow`, `deduplication_keeps_distinct_revisions_and_order_is_deterministic`, `unresolved_tool_result_is_required_and_untrusted`, `handoff_reconstructs_checkpoint_for_smaller_replacement_context`, `optimization_preserves_mandatory_context_and_tracks_savings`, `unchanged_reference_is_reused_only_for_matching_revision`, `model_failover_recalculates_bounded_category_budget`, `session_history_is_bounded_and_zero_budget_keeps_required_error`.
- Tool tests pending: `unknown_and_missing_policy_default_to_safe_decisions`, `permission_is_scoped_to_task_workspace_and_kind`, `scoped_sensitive_action_requires_explicit_approval`, `approval_is_bound_once_and_rejects_replay_expiry_and_mismatch`, `policy_cancellation_unknown_outcome_and_untrusted_content_override_approval`, `capacities_bound_permission_approval_and_audit_state`.
- All pending tests require compile/test/fmt verification in `DEFERRED_HOME`; no test is marked PASS from static review.

### Suspected compilation/runtime risks

- `cargo check`/`cargo test` were not executed, so signatures, re-exports and edition/toolchain compatibility of the newly added context and permission APIs remain unverified.
- Native crash timing, provider dispatch ordering, persistence durability, Windows target validation and execution-boundary behavior require HOME_MODE evidence; static review cannot promote these to confirmed runtime defects.

## STORE-DESIGN-001 — 2026-12-11

- Thiết kế đã cập nhật; không có source implementation, serialization hoặc migration nào được thực hiện.
- Chưa chạy HOME_MODE acceptance tests: round-trip, rollback, interrupted write/crash recovery, unknown tool outcome, quota reservation, identity, migration/version, corruption, approval invalidation, retention và credential isolation.
- Deferred boundaries: SQLite/WAL crash durability, Windows flush/path behavior, credential namespace, corruption fixtures, archive/retention worker và single-active-task restore integration.

## TOOL-DOMAIN-001 — 2026-12-11

- Static review đã hoàn tất cho `tool_permissions.rs` và `tool_permissions_tests.rs`; chưa đánh dấu compile/test là PASS.
- Chưa chạy `cargo check`, `cargo test`, fmt hoặc clippy vì OFFICE_MODE cấm Rust/Cargo execution; trạng thái `DEFERRED_HOME`.
- HOME_MODE còn phải xác minh integration với scheduler/journal dispatch, Windows path validation, OS sandbox/execution boundary, MCP/terminal/network adapters và native runtime.

## TOKEN-DOMAIN-001 — 2026-12-11

- Static review đã hoàn tất cho `native/crates/orbit_agent/src/context.rs` và `tests/context_tests.rs`; không đánh dấu runtime/compile là PASS.
- Chưa thực thi `cargo check`, `cargo test`, fmt hoặc clippy; nguyên nhân: OFFICE_MODE cấm Rust/Cargo compilation và test execution. Trạng thái: `DEFERRED_HOME`.
- HOME_MODE cần chạy regression mới cho context optimization, xác minh integration với model routing/gateway và kiểm tra bounded-memory behavior trên native workspace.

Danh sách kiểm thử prototype HTML chưa hoàn thành (từ UI-005-QA.md, BLOCKED) cần chuyển sang native. Ánh xạ mỗi khoản nợ sang subsystem native tương ứng. Không đánh dấu PASS cho test chưa chạy.

Nguồn lịch sử: `docs/archive/reports/UI-005-QA.md`. Browser evidence mới: Playwright MCP chạy ngày 2026-12-10; native verification vẫn chưa bắt đầu.

| STT | Kiểm thử prototype chưa hoàn thành | Mức xác minh prototype | Subsystem native tương ứng | Crate/module Orbit đề xuất | Phân loại xử lý | Ghi chú |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Keyboard navigation | Prototype PASS; native chưa chạy | Keymap / input | crates/keymap_editor/, crates/gpui/ | ADAPT | Playwright focus traversal; Zed đã có default-windows.json + keymap_editor |
| 2 | Focus trap & focus restoration | Prototype PASS; native chưa chạy | Modal / focus | crates/command_palette/, crates/gpui/ | KEEP / ADAPT | Command Palette Esc trả focus về nút mở |
| 3 | Accessible names | Prototype PASS; native chưa chạy | Accessibility / UI | crates/ui/, crates/gpui/ | ADAPT | Snapshot và targeted accessible-name check pass |
| 4 | Localization | Prototype PASS; native chưa chạy | Settings / i18n | crates/settings/, assets/ | ADAPT | EN/VI switch pass; giữ technical identifiers |
| 5 | Font scaling | Chưa chạy | Theme / text | crates/theme/, crates/gpui/, DESIGN_TOKENS.json | ADAPT | fontScale 0.9–1.5 |
| 6 | Text overflow | Chưa chạy | UI components | crates/ui/, crates/gpui/ | ADAPT | single-line ellipsis + tooltip |
| 7 | Notification lifecycle | Prototype PASS; native chưa chạy | Notifications | crates/notifications/ | KEEP / ADAPT | dedupe, persistent error, history và DND pass |
| 8 | Orb lifecycle | Prototype PASS; native chưa chạy | Agent UI / Orb | crates/agent_ui/ (OrbCompanion) | NEW | Working/Rate limited/Error/Success/Idle states pass |
| 9 | Reduced Motion | Prototype PASS; native chưa chạy | GPUI animation / settings | crates/gpui/, crates/zed/src/zed.rs (`init_reduce_motion`) | ADAPT | root flag và 0s transition pass |
| 10 | Workspace persistence | Prototype PASS; native chưa chạy | Workspace / DB / settings | crates/workspace/, crates/db/, crates/settings/ | KEEP / ADAPT | localStorage state survives reload for tested settings |
| 11 | Agent draft persistence | Implementation PASS; browser DEFERRED_HOME | Agent / settings / DB | crates/agent/, crates/agent_settings/, crates/db/ | EXTEND | Node VM round-trip pass; browser reload chờ Owner xác nhận policy localhost/Playwright |
| 12 | Runtime regression | Chưa chạy | Toàn bộ native shell | Tất cả crate trên | — | Chạy sau khi có native build |
| 13 | Idle performance | Chưa chạy | Telemetry / profiler (tắt) | crates/telemetry/ (DISABLE), crates/miniprofiler_ui/ | ADAPT | Đo idle RAM/CPU, không gửi cloud |

## 2. Trạng thái nợ

- UI-005 và UI-005-FIX giữ nguyên lịch sử `PARTIAL`.
- UI-005-QA-FIX có implementation/static verification `PASS`; browser verification `DEFERRED_HOME` do chưa có Owner confirmation cho localhost/Playwright, native/runtime debt chưa chạy.
- Các khoản đã ghi `Prototype PASS` chỉ xác nhận prototype browser; native verification vẫn `NOT_STARTED` cho đến khi có native build.

## 3. Cách chuyển sang native

- Mỗi khoản nợ trên được chuyển thành task kiểm thử native trong giai đoạn sau (không phải ARCH-001).
- Không đánh dấu `PASS` cho bất kỳ khoản nào cho đến khi có bằng chứng chạy trên native build Orbit.

## 4. Ghi chú ARCH-002

- ARCH-002 đã mapping các nợ verification này vào specification native (orbit_ui, orbit_store, orbit_agent, orbit_tasks).
- Native counterpart của toàn bộ khoản nợ giữ trạng thái `NOT_STARTED` cho đến khi CORE-001 build thành công tại nhà và chạy kiểm thử.

- UI-007 latest offline evidence: node --check passed for 11 prototype JS files; prototype/tests/ui007_regression.js passed 5 checks. Browser verification remains DEFERRED_HOME.
- UI-008 verification: offline Node syntax passed for 11 JS files; UI-007 regression passed 5 checks and UI-008 review passed 5 checks. Deferred: browser keyboard/focus/responsive QA, native Zed Git/diff integration, real revision/conflict checks and all real Git boundaries.
- UI-009 verification: `node --check` and existing UI-007/UI-008 regressions remain required; targeted `prototype/tests/ui009_cli_preview.js` covers slash commands, bounded output, safe undo/stop and unknown command handling. Deferred: real terminal, TTY/EOF/Ctrl+C, structured JSON stream, native handoff and browser accessibility.
- Latest result: 12 JS files passed syntax check with 0 failures; existing UI-007/UI-008 regression passed 10 checks; UI-009 CLI preview regression passed 6 checks. This does not close deferred terminal/native/browser debt.
- UI-010 verification: targeted `prototype/tests/ui010_context_controls.js` covers context accounting, mandatory preservation, optional attachment/session isolation, approval lifecycle/expiry/replay and cancellation state. Deferred: native read-model bridge, real provider usage, expiry clock, browser accessibility and runtime approval enforcement.
- Latest UI-010 result: 13 JS files passed syntax check with 0 failures; UI-007/UI-008 passed 10 checks, UI-009 passed 6 and UI-010 passed 13. This does not close native/browser/provider or real approval enforcement debt.
- UI-010-HOTFIX browser debt: verify composer/send visibility and notification-control absence at 1280x720, 1440x900, 1920x1080; resize/maximized/taskbar; DPI/font 100/125/150/200%; long conversation/multiline prompt; terminal open/closed; EN/VI overflow; toast/history non-obstruction. No browser run in OFFICE_MODE.
- UI-010-HOTFIX static result: 14 JS files passed syntax check with 0 failures; UI-007/UI-008 10, UI-009 6, UI-010 context 13 and layout hotfix 7 checks passed. Browser/DPI/taskbar/zoom acceptance remains open.
- UI-011 visual verification debt: browser visual review, all nine routes/overlays, responsive layout, accessibility/focus, EN/VI overflow, DPI/font scaling, composer visibility, Orb/reduced motion, notifications and regression interaction audit remain `DEFERRED_HOME`/owner review. Static Node checks do not approve v2 Design Freeze.
- UI-011 latest static result: 15 JS files passed syntax check with 0 failures; regression totals UI-007/UI-008 10, UI-009 6, UI-010 context 13, hotfix 7 and UI-011 visual-system 12. Browser visual/DPI/accessibility and owner approval remain open.
- UI-011 acceptance update: 36 existing UI-007–UI-010 checks preserved; 12 targeted visual-system checks added. Remaining debt is Owner review of actual interface plus browser visual/composition/accessibility/DPI/responsive verification; no Design Freeze claim.
- Final UI-011 static run: 15 JS syntax checks and 48 total prototype regression checks passed (36 preserved + 12 redesign). This remains static evidence only; visual approval and browser/native verification are open.
- UI-011-FIX latest static result: 9 prototype JS files passed syntax; 48 existing checks plus 12 targeted Agent UX checks passed (60 total). Deferred: actual screenshot/browser review, responsive/DPI/accessibility, EN/VI visual audit and native GPUI validation.
- UI-011-FIX-02 evidence: confirmed and fixed legacy Orb fixed/absolute/inline positioning collision with a dedicated 42px flex row above the composer. Playwright bounds at 1280x720, 1440x900 and 1920x1080 show zero intersections with header, tabs, History, close, conversation, composer and status; reduced-motion animation is `none`; History/close clicks succeeded; console has 0 new errors. `ui011_fix02_orb_layout.js` passes 8 checks. Remaining: narrow resize drag completion, browser zoom/DPI/taskbar, long EN/VI labels, nine-route audit, owner approval and native validation.
- UI-011-FIX-03 evidence: actual Playwright mouse down/move/up verified sidebar, Agent and bottom splitters at 1280x720, 1440x900 and 1920x1080, including release outside, min/max clamping, double-click reset, reload persistence, workspace-mode switching and panel hide/show. Confirmed direct visual sizing avoids per-move rerender; 13 targeted checks pass. Remaining: DPI/font/zoom/taskbar matrix, full route audit, owner approval and native validation.
- UI-011-FIX-04 evidence: actual mouse dragging reached 260, 300, 360, 420, 500 and 600px; container-query dropdown/segmented transitions, mode/model preservation, send/stop bounds, chip wrapping, synthetic long EN/VI labels, changed-file wrapping and Orb containment were inspected. 13 adaptive checks pass; remaining DPI/font/zoom/taskbar, all-route visual/a11y review, owner approval and native validation.
- IDE-CORE-001 | STATIC AUDIT ONLY | Pending HOME_MODE acceptance for 14 IDE capability groups: real filesystem/worktree mutations, save/autosave/dirty recovery, editor input/clipboard/multi-cursor/splits, Quick Open, search/replace, terminal/shell, Problems, Git operations, LSP, debugger/DAP, extensions/settings restore, keymap conflicts and Orbit context bridge. Source inspection is not closure evidence.
- IDE-CORE-002-PREVIEW | PROTOTYPE VERIFIED | Playwright covered synthetic create/rename/delete with confirmation, duplicate validation, context menu, editable buffer, dirty/save, undo/redo, Quick Open, shortcuts and Agent context. No application exception observed; Playwright wrapper logged one already-handled dialog message. Pending native tests: real file/worktree mutation, buffer transaction/undo, keyboard IME/clipboard, save conflict/recovery, path permission and event bridge.
- UI-011-FIX browser evidence (2026-12-11): Owner authorization cho local Playwright đã được ghi vào `AGENTS.md`; Live Server hiện hữu `127.0.0.1:5500/prototype/` được kiểm tra DOM/console/responsive tại 1280x720, 1440x900, 1920x1080. Một defect confirmed ở inline `Orb right` làm mascot lệch khỏi Agent panel đã sửa và kiểm tra lại; console mới 0 error, composer không vượt status bar, reduced-motion animation `none`, notification/DND không xuất hiện trong Agent panel. Chỉ đóng các phần này; vẫn mở DPI/font scaling, taskbar/zoom, 9 routes/overlays, keyboard/EN-VI visual audit, owner visual approval và native GPUI/Cargo.
## IDE-CORE-003-PREVIEW | PARTIAL | 2026-12-11

- Prototype evidence complete for synthetic editable buffers, bounded token presentation, Rust/HTML/CSS/TypeScript/JSON/Python/Markdown/plaintext fixtures, gutter/status, settings persistence and responsive overflow checks.
- Exact offline tests: all prototype JS `node --check`; `ui007_regression.js` 5 + UI-008 review 5; `ui009_cli_preview.js` 6; `ui010_context_controls.js` 13; `ui010_hotfix_layout.js` 7; `ui011_fix02_orb_layout.js` 8; `ui011_visual_system.js` 12; `ui011_fix_regression.js` 12; `ui011_fix03_resize_regression.js` 13; `ui011_fix04_adaptive_layout.js` 13; `ide_core_002_preview.js` 23; `ide_core_003_editor.js` 34. Total regression checks: 151.
- HOME_MODE pending: `IDE_CORE_003_NATIVE_EDITOR`, `IDE_CORE_003_LSP_DIAGNOSTICS`, `IDE_CORE_003_GIT_GUTTER_BLAME`, `IDE_CORE_003_FOLDING_CURSOR_MAPPING`, `IDE_CORE_003_IME_CLIPBOARD`, `IDE_CORE_003_LARGE_BUFFER`, `IDE_CORE_003_SETTINGS_RESTORE`, `IDE_CORE_003_ACCESSIBILITY_DPI`, `IDE_CORE_003_REAL_FILESYSTEM_BOUNDARY`.
- Browser debt remains for Japanese IME, clipboard, real zoom/DPI/taskbar, large buffers, native GPUI frame budget, all routes/overlays, accessibility audit and owner visual approval. Static/prototype PASS does not close native debt.
- IDE-CORE-003-PREVIEW-FIX-01 implementation debt: native fold/display-map integration, real buffer revision mapping, IME/clipboard, diagnostics/LSP, Git gutter/blame, large-buffer performance and native accessibility/DPI remain open; prototype evidence must not close them.
- IDE-CORE-003-PREVIEW-FIX-01 exact offline checks: `prototype/tests/ide_core_003_fix01_editor_rendering.js` (22), `prototype/tests/ide_core_003_editor.js` (34), `prototype/tests/ide_core_002_preview.js` (23), `prototype/tests/ui007_regression.js` (5), `ui008_review_regression.js` (5), `ui009_cli_preview.js` (6), `ui010_context_controls.js` (13), `ui010_hotfix_layout.js` (7), `ui011_fix_regression.js` (12), `ui011_fix02_orb_layout.js` (8), `ui011_fix03_resize_regression.js` (13), `ui011_fix04_adaptive_layout.js` (13), `ui011_visual_system.js` (12): 173 PASS.
- HOME_MODE pending cases: actual native compile/runtime, real fold cursor/selection/scroll mapping after edits, IME/clipboard, real filesystem boundary, DPI 100/125/150/200%, taskbar/zoom, large buffers, all routes/overlays, accessibility/EN-VI audit and owner visual approval. Current Playwright wrapper dialog message is not treated as application PASS or failure.
## AGENT-RUNTIME-001 — 2026-12-13

| Item | Scope | Evidence | Status |
| :--- | :--- | :--- | :--- |
| AGENT-RUNTIME-001-DOMAIN | Shared runtime command/event lifecycle | 111 domain tests pass; fmt, targeted Clippy and zed check pass | CLOSED |
| AGENT-RUNTIME-001-SIDE-EFFECTS | Provider/tool/MCP/shell/file side effects | Synthetic adapters only; no real executor path | CLOSED_FOR_SCOPE |
| AGENT-RUNTIME-001-DURABILITY | Restart persistence and durable recovery | In-memory runtime by approved scope; no restart claim | DEFERRED_HOME |
| AGENT-RUNTIME-001-UI-BRIDGE | Live GPUI worker subscription/navigation | Read-model adapter wired; live worker/event integration remains | OPEN |
| AGENT-RUNTIME-001-UI-FULL-SUITE | Unfiltered `agent_ui --lib` environment suite | 165/615 passed, 450 failed; focused `orbit_management` 5/5 passed | BLOCKED_ENVIRONMENT |

## AGENT-RUNTIME-002 — 2026-12-13

| Item | Scope | Evidence | Status |
| :--- | :--- | :--- | :--- |
| AGENT-RUNTIME-002-WORKER | Background owner, typed commands, shutdown/cancellation | 17 worker/runtime tests pass; bounded queue and shutdown snapshot covered | CLOSED_FOR_SCOPE |
| AGENT-RUNTIME-002-CLIENTS | GPUI/CLI shared contract | `GpuiRuntimeClient` and `CliRuntimeClient` contract test pass; no cross-process claim | CLOSED_FOR_SCOPE |
| AGENT-RUNTIME-002-UI-FIXTURE | Existing full `agent_ui --lib` failures | 165/615 pass, 450 fail; 3 representative tests panic on missing `settings/default.json` at `util.rs:656` | BLOCKED_ENVIRONMENT |
| AGENT-RUNTIME-002-GPUI-EVENT-CONSUMER | Continuous event subscription and UI resynchronization | Worker event API exists; full GPUI consumer lifecycle remains to be integrated | OPEN |
| AGENT-RUNTIME-002-DURABILITY | Durable restart and cross-process session ownership | Not implemented; STORE-001 required | DEFERRED_HOME |

## GATEWAY-001 — 2026-12-13

| Item | Scope | Evidence | Status |
| :--- | :--- | :--- | :--- |
| GATEWAY-001-P0-ADAPTERS | Groq/OpenRouter request/auth/stream/usage adapters | 7 deterministic provider fixtures; official endpoint/protocol review; 125 Orbit tests | CLOSED_FOR_SCOPE |
| GATEWAY-001-TRANSPORT-POLICY | HTTPS destination, no redirects, timeout metadata, bounded prompt/event, redaction | Isolated policy and oversized/destination fixtures PASS; actual live TLS/network not exercised | CLOSED_FOR_SCOPE |
| GATEWAY-001-CANCELLATION | Background stream cancellation and terminal identity | Barrier-controlled fixture emits one `Cancelled` event and rejects replay | CLOSED_FOR_SCOPE |
| GATEWAY-001-RUNTIME-DELIVERY | Provider stream to worker and normalized runtime event path | Background provider sink fixture PASS; full GPUI conversational consumer remains | CLOSED_FOR_SCOPE |
| GATEWAY-001-LIVE-INFERENCE | Authorized real request with current zero-cost/quota evidence | No owner authorization, credential or current zero-cost ceiling supplied | LIVE_INFERENCE_NOT_RUN |
| GATEWAY-001-CREDENTIAL-DURABILITY | Approved durable Orbit credential storage | Process-local constructor only; no plaintext persistence added | DEFERRED_STORE_001 |
| GATEWAY-001-MODEL-DISCOVERY | Bounded verified discovery/cache and availability projection | No network discovery or continuous polling implemented | DEFERRED_STORE_001 |

## STORE-001 — 2026-12-13

| Item | Evidence | Status |
| :--- | :--- | :--- |
| STORE-001-SCHEMA | `orbit_store` schema version 1, WAL, foreign keys, integrity check; fresh/reopen fixture PASS | CLOSED_FOR_SCOPE |
| STORE-001-TRANSACTION | Savepoint rollback fixture PASS; task intent is durable before local dispatch | CLOSED_FOR_SCOPE |
| STORE-001-SESSION-TASK | Runtime restart fixture restores session/turn/task; 92 targeted tests PASS | CLOSED_FOR_SCOPE |
| STORE-001-UNKNOWN-OUTCOME | Running/unknown and approval-pending records are not auto-replayed; no blind claim/replay | CLOSED_FOR_SCOPE |
| STORE-001-CREDENTIALS | Redaction fixture PASS; only references/metadata are persisted, no Zed credential access | CLOSED_FOR_SCOPE |
| STORE-001-CRASH-HARNESS | No process-kill/interruption harness executed; full journal/checkpoint/quota transition restore remains incomplete | OPEN |
| STORE-001-CROSS-PROCESS | Thread-safe connection exists, but multi-process ownership/lock semantics are not yet proven | OPEN |
| STORE-001-GPUI-RESTORE | Runtime/worker API is wired; complete GPUI history/read-model resynchronization is not verified | OPEN |

## TOOL-RUNTIME-001 — 2026-12-13

| Item | Evidence | Status |
| :--- | :--- | :--- |
| TOOL-RUNTIME-001-BOUNDARY | Typed workspace boundary, containment, protected path, bounded I/O, revision and reparse rejection fixtures pass | CLOSED_FOR_SCOPE |
| TOOL-RUNTIME-001-MUTATION-JOURNAL | Runtime permission gate and durable intent precede mutation; authorized create/undo fixture pass | CLOSED_FOR_SCOPE |
| TOOL-RUNTIME-001-COMMAND | Explicit executable/cwd/env, bounded output, timeout/cancel and shell/package-manager rejection implemented; synthetic executable fixture pass | CLOSED_FOR_SCOPE |
| TOOL-RUNTIME-001-GIT | Fixed local status/diff arguments and credential/remote suppression are implemented | OPEN_FIXTURE |
| TOOL-RUNTIME-001-EDITOR | Dirty-buffer/revision bridge and user-vs-agent change attribution are not integrated with native editor buffers | OPEN |
| TOOL-RUNTIME-001-LSP | Diagnostics are fail-closed unavailable; no LSP/package-manager auto-activation proof yet | DEFERRED_REVIEW |
| TOOL-RUNTIME-001-OS-ISOLATION | No OS-level process/network sandbox claim; symlink privilege and cross-process fixtures remain unverified | OPEN |
| TOOL-RUNTIME-001-REVIEW | Change ledger and safe undo for agent-created files only; accept/reject/hunk UI and broader undo kinds remain | OPEN_REVIEW_001 |

## REVIEW-001 — 2026-12-13

| Item | Evidence | Status |
| :--- | :--- | :--- |
| REVIEW-001-LEDGER | Bounded records include identity, path, original/result revision, origin and disposition | CLOSED_FOR_SCOPE |
| REVIEW-001-ACCEPT | Accept is a state-only action with no file/Git side effect | CLOSED_FOR_SCOPE |
| REVIEW-001-REJECT | Reject uses exact-revision undo through permission and durable-intent gates; conflict remains fail-closed | CLOSED_FOR_SCOPE |
| REVIEW-001-DIFF | Git status/diff transport exists, but unified/side-by-side hunk parsing, grouping and navigation are not implemented | OPEN |
| REVIEW-001-EDITOR | Native dirty buffer and user/external change events are not connected to the ledger | OPEN |
| REVIEW-001-DURABILITY | Review disposition is in-memory and not restored from `orbit_store` | OPEN |
| REVIEW-001-UNDO | Modified/Deleted/Renamed undo and non-destructive reject flows remain unavailable | OPEN |

## ORBIT-MASTER-REVIEW-001 — 2026-12-13

| Defect / debt | Severity | Evidence / action | Status |
| :--- | :--- | :--- | :--- |
| ORBIT-MASTER-REVIEW-001-D01 | P1 | Unsandboxed Agent command execution was reachable behind a denylist; public executor now returns `Unavailable`, regression fixture PASS | CLOSED_FOR_SCOPE |
| ORBIT-MASTER-REVIEW-001-D02 | P1 | Post-side-effect review/journal persistence errors could escape as generic runtime errors; action now becomes `OutcomeUnknown`, regression mutation/store boundary PASS | CLOSED_FOR_SCOPE |
| ORBIT-MASTER-REVIEW-001-D03 | P1 | Change attribution used latest session turn; task-turn binding plus two-turn regression now preserves original turn | CLOSED_FOR_SCOPE |
| ORBIT-MASTER-REVIEW-001-D04 | P2 | ADS/device-name path violations were not explicitly rejected/classified; boundary checks and regression fixture added | CLOSED_FOR_SCOPE |
| ORBIT-MASTER-REVIEW-001-STORE | P1 | Journal/checkpoint/quota/review records are not fully restored into runtime; no process-interruption harness | OPEN |
| ORBIT-MASTER-REVIEW-001-BUFFER | P1 | Native dirty-buffer/editor revision bridge is not connected; agent mutation cannot yet detect unsaved user buffer state | OPEN |
| ORBIT-MASTER-REVIEW-001-GIT | P2 | Git helper/repository fixture and safe staging/review UI are not integrated | OPEN |
| ORBIT-MASTER-REVIEW-001-UI | P2 | GPUI event consumer, conversation streaming and Review Changes controls are not fully wired to Orbit runtime | OPEN |
| ORBIT-MASTER-REVIEW-001-MILESTONES | P1 | SKILLS/MCP, full CLI shared runtime, E2E, QA, release and final handoff have no verified implementation authority | DEFERRED_MILESTONE |

# ORBIT-PRE-RELEASE-002 - 2026-12-16

- PASS, scoped: `InspectDiagnostics` routes through the existing native project diagnostics service and returns its actual bounded text. A native GPUI end-to-end diagnostic fixture was not run, so visual Problems-panel acceptance remains open.
- PASS, scoped: shared runtime clients expose non-blocking event draining; isolated CLI `ask` observed `SessionUpdated` and `TurnUpdated`. This is not yet a continuous GPUI subscription or full native event-to-view acceptance.
- PASS: `orbit_agent` lib 60/60; offline locked check for `orbit_agent`, `orbit_cli`, `agent_ui`; fmt and Clippy `-D warnings` pass; isolated CLI help/status/ask pass; Cargo.lock hash unchanged.
- OPEN: native unified/side-by-side diff, hunk navigation, accept/reject/undo/conflict UI and continuous worker-event rendering; live provider/MCP; complete CLI matrix; performance baselines; full `agent_ui` regression because the known context-completion test remains bounded/hung. No release build or launch was performed.

# ORBIT-PRE-RELEASE-003 - 2026-12-16

# ORBIT-CORE-ACCEPTANCE-001 - 2026-12-16

# NATIVE-REVIEW-CLOSURE-001 - 2026-12-16

## NATIVE-REVIEW-CLOSURE-001 RESUME - 2026-12-17

- **CLOSED_FOR_SCOPE:** Disposable deterministic Agent mutation fixture reaches native diff rendering and the production review entity path; Accept/Reject state transitions and restart restoration are verified by the fixture.
- **OPEN / NATIVE-UI:** GPUI `simulate_click` did not dispatch to the labeled Button handlers, so actual native mouse-click acceptance is not promoted to PASS. Dirty-buffer conflict, user-edit conflict, rename/delete presentation and running-executable review remain open.
- **OPEN / ENVIRONMENT:** Full `agent_ui --lib` regression remains outside this gate because of the known upstream fixture/context-completion environment issue; the consolidated Orbit regression remains `169/169`.

- **CLOSED_FOR_SCOPE:** Orbit records now reach native `BufferDiff`/`MultiBuffer`/`SplittableEditor`; the original side is read-only durable evidence and the modified side is the actual project buffer. Open-file and hunk navigation controls are wired.
- **CLOSED_FOR_SCOPE:** Accept/Reject/Undo controls dispatch existing `RuntimeCommand` review/undo paths; revision, permission, durable journal, duplicate and conflict handling remain authoritative in `orbit_agent`.
- **OPEN / NATIVE-UI:** Production UI interactions for create/modify, multiple files/hunks, Accept/Reject/Undo, dirty-buffer conflict and restart disposition were not exercised because no deterministic Agent mutation fixture is exposed by the native worker. Backend regression evidence is not promoted to native PASS.
- **OPEN / P1:** Rename diff requires a two-path native artifact and remains explicitly unavailable in the Orbit diff pane; records without original content remain unavailable. No unrelated Git working-tree diff is substituted.

- **CLOSED_FOR_SCOPE:** Native `InspectDiagnostics` now exposes typed file identity, source range, severity, message and source through the existing project/buffer service; targeted compile/test and Clippy evidence is PASS.
- **OPEN / P1:** Orbit changes still lack a native `buffer_diff` review artifact wired to `ChangeRecord`; hunk navigation, side-by-side presentation, Accept/Reject/Undo, conflict handling and restart verification remain required.
- **OPEN / P1:** Complete native conversation streaming, approval/denial, controlled command outcomes, CLI ownership and disposable-profile E2E have not been accepted as one workflow.
- **OPEN / POLICY:** Live provider and MCP transport remain not run under local-first/Zero Cost policy. No OS-level sandbox claim is made.

- **PASS, scoped:** AgentPanel has one bounded event-driven GPUI consumer using `WeakEntity`; focused management tests 5/5 and native debug build/startup smoke pass. Full streaming/tool/approval UI lifecycle is not yet accepted.
- **PASS:** Orbit PE metadata and disposable profile guard are verified. Missing verification profile fails before store access; explicit disposable profile opens successfully. Normal default profile is preserved outside verification mode.
- **PASS:** consolidated regression 169/169, focused management 5/5, fmt/check/Clippy/diff, final native debug build and disposable launch pass. CLI latency baseline is measured, not optimized without evidence.
- **OPEN:** native diff/review still lacks actual Orbit `ChangeRecord` diff artifact/hunk/accept/reject UI; diagnostics returns bounded text but not a typed range/severity/navigation result; full CLI lifecycle and actual IDE/CLI command acceptance remain incomplete.
- **OPEN / POLICY:** live provider inference and MCP process transport/durable execution remain NOT_RUN/disabled by local-first policy. Autonomous commands remain unavailable without OS containment; no sandbox claim is made.
- **OPEN:** `message_editor::tests::test_context_completion_provider_mentions` remains a bounded hang from prior evidence; root cause is UNKNOWN and no skip/timeout weakening was introduced. Full `agent_ui` regression is not PASS.

## NATIVE-REVIEW-CLOSURE-001 FINAL ACCEPTANCE — 2026-12-18

- **CLOSED_FOR_SCOPE:** GPUI click-dispatch cause is established: `simulate_click` required a preceding mouse-move for hitbox hover/capture. The production `ButtonLike` handler path remains unchanged; the existing fixture now uses real event dispatch.
- **CLOSED_FOR_SCOPE:** The deterministic fixture verifies event-driven Open/Prev/Next/Undo/Accept and Reject-conflict, disk/user-change preservation, duplicate protection and durable restart states. `undo_change` now persists successful Undo as `Rejected`.
- **OPEN / P1:** T09 review-pane dirty-buffer acceptance remains unverified end-to-end. `AgentPanel::execute_native_buffer_operation` contains the fail-closed dirty/external checks, but no safe native Review fixture with an unsaved buffer was completed.
- **OPEN / P2:** T03 management-level changed-file navigation and T06 clean native Reject were not fully exercised; T08/T15 are scoped PASS. Rename/delete presentation remains explicit unavailable. Running executable startup was verified only to Restricted Mode, not Review Changes.
- **Verification:** consolidated Orbit regression `169/169`, focused native review fixture `1/1`, fmt/check/Clippy/diff-check and debug build PASS. Full `agent_ui --lib` remains NOT_RUN/known-hang debt; no OS sandbox, live provider/MCP or release claim is made.

## NATIVE-REVIEW-CLOSURE-001 REMAINING GATES — 2026-12-18

- **BLOCKED_BY_OWNER_ASSISTANCE / P1:** T09 cannot be promoted from OPEN with current authorized automation. A genuine Agent mutation profile is not available to the running executable, and fabricating ChangeRecord rows or adding a new automation/backend is prohibited.
- **NOT_STARTED_BY_DEPENDENCY:** T03 management changed-file navigation and T06 clean native Reject remain gated on T09. Existing fixture/backend evidence remains valid but is not reclassified as running-executable evidence.
- **PRESERVED:** full `agent_ui` known-hang debt, rename/delete unavailable state, no OS sandbox claim, local-first/Zero Cost Lock and no provider/MCP network execution.

- Reverify IDE/CLI ownership with matched database identity locking. Earlier debug executable used a process-local session namespace. Original Review export is unsuitable for reversal because stored preimage lost line breaks. Full agent_ui, policy-gated live integration and release remain open.

## AGENT-CONVERSATION-STREAMING-CLOSURE-001 — 2026-12-19

- **PARTIAL / P1:** Orbit runtime/backend has shared session, turn, context, routing, stream-event, cancellation and durable recovery machinery, but native AgentPanel does not consume Orbit conversation events into its composer/history/message view. It still renders the inherited ACP `ConversationView` path.
- **VERIFIED BACKEND:** runtime `17/17` and worker `8/8` targeted tests pass, including deterministic stream lifecycle, stale/duplicate events, cancellation and restart persistence. This does not constitute native UI or executable acceptance.
- **OPEN / P1:** C04/C09/C20 require a production Orbit UI bridge for composer submission, session history, incremental `RuntimeEvent::StreamText` rendering, cancellation and coherent native workflow. No second runtime/event bus was introduced.
- **PRESERVED / P2:** `test_active_thread_serialize_and_load_round_trip` exceeded the bounded 60-second limit and was stopped; full `agent_ui` remains NOT_RUN/known-hang debt. No timeout, skip or weakened assertion was added.
- **POLICY:** live provider/MCP transport remains disabled by local-first/Zero Cost Lock; no OS sandbox, executable Review, release or live inference claim is made.

## 2026-12-19 — FINAL VERIFICATION CHECKPOINT

- **VERIFIED:** T03/T06 existing fixture scope `1/1`, conversation backend `17/17 + 8/8`, locked offline check, targeted Clippy `-D warnings`, fmt and diff-check all pass after the minimal selector lint fix.
- **OPEN / P1:** Native Orbit conversation composer/history/stream bridge remains unimplemented in `AgentPanel`; C04/C09/C20 are not promoted from backend evidence. T09 dirty-buffer running-executable acceptance remains `DEFERRED_PRE_RELEASE_BLOCKER`.
- **PRESERVED / P2:** inherited `agent_ui` bounded-hang debt, rename/delete unavailable state, and lack of live provider/MCP or OS sandbox evidence remain unchanged. No unsupported PASS claim was added.

## 2026-12-19 — ORBIT-FINAL-SPRINT M02 CHECKPOINT

- **CLOSED_FOR_SCOPE:** Native Orbit session shell is connected to the existing runtime/store: new/select session, durable turn history, draft composer, prompt submission, cancellation request and event status/transcript refresh are implemented and compiled.
- **OPEN / P1:** Native acceptance for context attachments, model selection, actual provider-backed incremental stream, plan/task/tool timeline, approval/denial and restart interaction remains incomplete. Backend tests do not promote these to native UI PASS.
- **PRESERVED / P1/P2:** T09 dirty-buffer running-executable Review blocker, full `agent_ui` known hang, live provider/MCP policy debt, rename/delete limitation and no OS sandbox claim remain unchanged.

## 2026-12-19 — ORBIT-FINAL-SPRINT M03 CHECKPOINT

- **VERIFIED / scoped:** typed command safety fixtures and provider/Skills/MCP policy fixtures are included in `orbit_agent` `60/60`; disposable CLI help/status/ask entry points pass with explicit provider dispatch.
- **OPEN / P1:** complete CLI session/history/context/model/approval/command/cancellation/ownership/recovery lifecycle is not verified as one workflow. `orbit_cli` has no unit tests of its own, so the binary probe remains the primary entry-point evidence.
- **PRESERVED:** autonomous command execution remains unavailable without enforceable OS containment; no OS sandbox or unrestricted shell PASS claim is made.

## 2026-12-19 — ORBIT-FINAL-SPRINT M04/M05 CHECKPOINT

- **VERIFIED / deterministic:** Skills/MCP `23/23` and provider adapter `7/7` tests pass for local policy, approval, schema, bounded output, identity, cancellation, failure and redaction boundaries.
- **OPEN / POLICY:** live MCP transport and live provider inference remain NOT_RUN. No credentials, private project content, paid fallback or external destination was used; deterministic adapter evidence is not operational/live evidence.

## 2026-12-19 — T09 DIRTY-BUFFER CLOSURE

- **CLOSED_FOR_SCOPE:** `OrbitDiffPane::submit_review` rejects review dispatch while the native `MultiBuffer` is dirty; the GPUI fixture proves unsaved content and disk are preserved, durable state stays `Pending`, and a clean retry after reload succeeds.
- **OPEN / RELEASE:** running-executable Review Changes acceptance, full `agent_ui` regression and rename/delete native presentation remain. T09 classification is `PASS_SCOPED_GPUI`, not full release acceptance.
- **PRESERVED:** the prior bridge/scheduler hang remains fixture-path debt only; no timeout, skip, bypass or unsupported PASS claim was added.
- **REGRESSION:** consolidated Orbit regression after the production guard is `169/169`; full `agent_ui` and running-executable acceptance remain separate gates.

## ORBIT-FINAL-SPRINT — NATIVE DEBUG BUILD CHECKPOINT — 2026-12-19

- **VERIFIED:** Correct-context pinned debug build from `native/` passed with exit `0` in `2m46s`; `orbit.exe` is x64/Windows CUI and debug runtime assets are present.
- **ROOT CAUSE CLOSED:** The earlier linker failure was caused by invoking Cargo from the repository root, which omitted `native/.cargo/config.toml` and mixed Rust `/MD` with WebRTC `/MT`. This was not fixed by weakening Spectre, CRT or dependency checks.
- **OPEN / RELEASE:** No release artifact/package, executable Native Review, complete native conversation/CLI lifecycle or full `agent_ui` verification is claimed. Preserve `RELEASE_BLOCKED` until those gates have evidence.
- **INTEGRITY:** Cargo.lock SHA-256 remains `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`; no generated target metadata is included in the working diff.

## NATIVE-REVIEW-CLOSURE-001 ACCEPTANCE BLOCKER RESOLUTION — 2026-12-18

- **OPEN / P1:** T09 remains unverified end-to-end. The attempted native-buffer extension used `Buffer::edit` and `Buffer::is_dirty`, configured `NativeBufferBridge`, and routed its receiver to `AgentPanel::execute_native_buffer_operation` while triggering the existing Undo Button with mouse-move plus click.
- **Confirmed blocker:** the focused GPUI test compiled but hung at `running 1 test` before assertion/exit, requiring bounded stop. The bridge/scheduler experiment was reverted; no bypass, fabricated record, or production safety weakening was introduced.
- **NOT_STARTED_BY_DEPENDENCY:** T03 management navigation and T06 clean native Reject remain gated on T09 PASS. The existing production dirty/external fail-closed guard and deterministic backend fixture evidence remain valid but do not close T09.
- **PRESERVED:** full `agent_ui` known-hang debt, no OS sandbox claim, local-first/Zero Cost Lock, no provider/MCP network execution and no new test/build claim for this checkpoint.

## CONTINUOUS PRODUCT DEVELOPMENT HANDOFF — T03/T06 — 2026-12-19

- **CLOSED_FOR_SCOPE:** T03 management changed-file navigation is verified in the existing deterministic GPUI fixture using the actual Review page button event and `OrbitDiffPane` deployment; attribution and unchanged disposition are checked.
- **CLOSED_FOR_SCOPE:** T06 clean native Reject is verified through the actual Reject Button. Successful review outcomes reload the open project buffer, while conflict/failed outcomes remain fail-closed; disk, buffer, durable state and duplicate safety are checked.
- **DEFERRED_PRE_RELEASE_BLOCKER / P1:** T09 dirty-buffer native acceptance remains OPEN. The earlier bridge/scheduler fixture hang is not reclassified as a production runtime deadlock. Running-executable Native Review remains unverified.
- **PRESERVED:** full `agent_ui` known-hang debt, rename/delete unavailable state, no OS sandbox claim, local-first/Zero Cost Lock and no provider/MCP network execution.


## 2026-12-26 — Regression
- Full agent_ui hang/regression debt closed for current test suite only. First 614/618, corrected view/focus and platform keymap, targeted 4/4, then 618 passed, 0 failed or ignored, 130.28s, exit 0. Six Orbit packages 188 passed. Preserve executable, performance, production provider and release gates.

- Owner confirmed live configuration unavailable. Preserve M05 production discovery/dispatch and M07-M12 acceptance gates. MCP approval covers isolated in-memory calls only. No external transport, paid fallback or live inference. No current release artifact.
