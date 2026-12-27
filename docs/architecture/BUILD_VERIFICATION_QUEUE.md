# BUILD_VERIFICATION_QUEUE — ARCH-001

## Windows release preparation — HOME_MODE

Static local audit only. Packaging BLOCKED. Release compilation, notice generation, installer, signing and runtime verification NOT_RUN. Paths below are relative to native/. Keep the acceptance gate below in force.

### Release inputs

- rust-toolchain.toml pins 1.100.0. crates/zed/RELEASE_CHANNEL selects stable. crates/zed/Cargo.toml declares version 1.31.0, package zed, default GUI binary orbit. Cargo.lock SHA-256 at inspection was c9a8359fd6074095929d67708e6e933844546fedaae10221998df6f8a6ef5b4c.
- Cargo.toml:1176–1188 sets limited debug information, thin LTO and one codegen unit with 16 for zed. The Windows script adds .cargo/bundle-config.toml, setting opt-level z, wildcard package optimization 3 and one codegen unit for zed. Record this override in release evidence. Exclude release-fast.
- Before any authorized build, close or explicitly accept the outstanding tests below. Confirm the approved Orbit version, source revision and dirty diff, lock hash, MSVC target (x86_64-pc-windows-msvc or aarch64-pc-windows-msvc), SDK and Inno Setup 6. Set ZED_WORKSPACE to the absolute native root, RELEASE_VERSION to the approved version and verify ZED_RELEASE_CHANNEL matches stable. Require locked dependencies and a fresh isolated staging directory.

### Windows packaging blockers

1. script/bundle-windows.ps1:116–135 expects zed.exe while the GUI emits orbit.exe. A reused target could supply stale Zed binaries. Select package zed and binary orbit explicitly, stage that exact target output as Orbit.exe and verify its hash. crates/orbit_cli/Cargo.toml:20 also emits orbit.exe. Keep its target directory separate and exclude it until CLI approval. The upstream package cli becomes bin/zed.exe alongside bin/zed at lines 235–239. Decide which launcher to ship and align its GUI lookup, shell wrapper and PATH entries.
2. Replace the upstream stable AppId, Zed executable and setup names, registry values, shell integration and AppUserModelID in script/bundle-windows.ps1:258 onward. Match the mutex to app_identifier() plus -Instance-Mutex in crates/zed/src/zed/windows_only_instance.rs:36. Review app-icon.ico and replace the ZedIndustries.Zed identity and publisher in crates/explorer_command_injector/AppxManifest.xml before enabling Explorer integration. Verify coexistence with Zed in an isolated installation test.
3. Reconcile crates/zed/resources/windows/zed.iss:68–78 against a hashed staging inventory. Include GUI, bin launchers, tools/auto_update_helper.exe, stable Explorer DLL and AppX, conpty.dll and OpenConsole.exe (x64 and arm64 for x86_64, arm64 for aarch64). Track the remote_server archive separately. Verify provenance, hashes and notices for the ConPTY 1.25.260710002-preview package before use.
4. Do not invoke the upstream wrapper as a preflight. Lines 376–390 include target preparation, license generation, builds, signing logic, ConPTY download and conditional CI upload. Keep downloads, signing, upload and installation disabled pending separate authorization.

### License notice gate

- Both Orbit GUI and CLI manifests declare GPL-3.0-or-later. LICENSE-GPL, LICENSE-APACHE, assets/themes/LICENSES (13,379 bytes), assets/icons/LICENSES (896 bytes), script/licenses/zed-licenses.toml and script/licenses/template.md.hbs are present. assets/licenses.md was absent. OpenLicenses reads that bundled asset in crates/zed/src/zed.rs:234–238. The installer file list has no explicit standalone license entries.
- Before compiling, prepare notices in a disposable staging copy. script/generate-licenses.ps1:4–39 can install cargo-about 0.8.2 and truncate the output. It writes theme and icon text before passing the same output path to cargo-about. It adds --fail only when ALLOW_MISSING_LICENSES is truthy. Do not assume the earlier sections survive.
- With approved local tooling, generate the code section separately from native/ using cargo about generate --fail -c script/licenses/zed-licenses.toml script/licenses/template.md.hbs -o <fresh-code-notices-file>. Require exit zero and a nonempty result. Apply the script’s entity replacements to that section. Combine the complete theme, icon and code texts into staged assets/licenses.md. Check all three sections against their inputs, reconcile shipped dependencies and external binaries, and include both root license texts and applicable third-party notices in the package inventory.
- After authorization, verify OpenLicenses in the packaged GUI, compare installed notices with staged hashes and record missing attributions as blockers. No license completeness claim follows from file presence.

## ORBIT-PRE-RELEASE-001 — 2026-12-14

- Development build gate passed with `cargo +1.100.0-x86_64-pc-windows-msvc build --offline --locked -j 1 -p zed --bin orbit`; preserve `native/target` cache and do not repeat this full debug build without a root cause.
- Startup gate passed only for a disposable profile and clean shutdown. Do not infer release readiness: the focused `agent_ui` hang, native diff/diagnostics/review, live provider/MCP and full CLI matrix remain queued.
- Next implementation target is `MONOLITH-NATIVE-003`/integration closure with targeted tests and Clippy; release command remains prohibited until the open acceptance debt is resolved or explicitly accepted.

## SKILLS-MCP-001 + CLI-001 — 2026-12-14

- Registry source and shared-runtime wiring is verified in development: 169 consolidated Orbit tests, 23 new Skills/MCP fixtures, CLI help/version, `agent_ui` check, fmt and Clippy pass.
- Do not claim live MCP readiness: `LocalFirstPolicy::mcp_enabled()` is false, so server state is `Disabled`; live stdio/remote transport, durable MCP intent/outcome records, and approval UI remain queued.
- CLI is a development target (`orbit_cli`, binary `orbit`) and does not replace the native `zed`/`orbit` GUI target. Complete CLI approval/streaming/recovery/conflict tests before release integration.
- Next milestone: `MONOLITH-NATIVE-003` for native diff/diagnostics and remaining CLI/Skills/MCP integration; no release compilation or GUI launch.

## RECOVERY + COMMAND + NATIVE REVIEW — 2026-12-13

- Recovery closure is verified for Windows process-exit ownership and typed checkpoint reopen; keep unknown outcomes unresolved and require reconciliation before side effects.
- Command runtime is split: explicit user-controlled typed process execution is verified through permission plus durable intent; autonomous Agent execution remains fail-closed pending OS containment and diagnostics integration.
- Native GPUI review list/disposition consumes durable change records; queue actual native diff artifact, hunk navigation and safe review actions. Do not claim visual acceptance without rendering evidence.
- Verification: 145 Orbit tests, bridge 1/1, Clippy/fmt/check/diff PASS. Full agent_ui remains bounded by the known context-completion hang and incomplete targeted management test.
- Next milestone: `SKILLS-MCP-001 + CLI-001`; no release compilation or executable launch.

## STORE-002-FIX + REVIEW-002 — 2026-12-13

- Gateway pre-dispatch durable authorization and zero-transport failure evidence passed; review persistence/restore and native bridge regressions passed in the 142-test consolidated run.
- Keep queued: OS-backed stale-owner recovery with generation, complete typed checkpoint restore, native changed-files/unified-diff review integration, and bounded diagnosis of the existing GPUI context-completion hang.
- No release compilation, executable launch, remote Git operation or Windows configuration change. Next milestone: `COMMAND-RUNTIME-001` after these debts are explicitly accepted or closed.

## STORE-002 — 2026-12-13

- Schema/runtime persistence implementation is verified by 141 consolidated Orbit tests, `orbit_store` 5/5, `orbit_agent` lib 35/35, GPUI bridge 1/1, protocol 1/1, Clippy, fmt, `orbit` check and unchanged Cargo.lock hash.
- Keep queued: strict gateway prepare/commit before provider start, typed checkpoint restore, quota-evidence restore, stale process ownership recovery and full `agent_ui` hang diagnosis.
- Historical test count is reconciled as 137 immediately before STORE-002 plus four new tests = 141; the older 138 label has no reproducible source-inventory evidence and is not used as current coverage.
- Next milestone: `REVIEW-002`; no release compilation or executable launch was performed.

## EDITOR-BRIDGE-001-FIX — 2026-12-13

- Asset lookup, GPUI native buffer integration, protocol, Orbit regression (`137` passed), Clippy, fmt, `orbit` check and scoped diff verification passed; `Cargo.lock` remains SHA-256 `9b6a265521ca68d93c46ab5b05ea907129fd44df7ca78c8616939f6cd6c4ebeb`.
- Full `agent_ui --lib` remains queued after the unrelated context-completion test exceeded 60 seconds. Do not claim the full suite PASS until that hang is diagnosed.
- Keep unsupported bridge operations and STORE-002 durable records in the queue; no release build or executable launch was performed.

## EDITOR-BRIDGE-001 — 2026-12-13

- Development verification PASS: pinned offline Orbit regression 138 tests; `agent_ui` coordinator protocol 1/1; fmt; Clippy `-D warnings` for `orbit_agent` and `agent_ui`; `cargo check --bin orbit`.
- `git diff --check` was run against the pre-existing dirty worktree; no source whitespace failure was observed, while Git emitted existing LF/CRLF conversion warnings.
- No release compilation, executable launch, provider request, credential access or Windows configuration change. Full GPUI buffer test remains blocked by the existing dev asset lookup mismatch; next queue is fix/approve that harness, then STORE-002 durable records and native runtime verification.

## CORE-CLOSURE-001 — 2026-12-13

- Development verification PASS: consolidated offline locked Orbit suite 138 tests; focused process-interruption recovery PASS; `agent_ui` lists 615 tests and focused management test PASS; fmt, Clippy (`-D warnings`) for `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent`, `orbit_store`, and `cargo check --bin orbit` PASS.
- No release compilation, executable launch, external provider request, credential access or Windows configuration change.
- Previous `NATIVE-BUFFER-001` queue is implemented at the coordinator boundary; remaining full GPUI fixture/harness verification and `STORE-002` durable request/checkpoint/quota/review records are next. Keep Agent command execution disabled until an OS-backed sandbox exists.

## MONOLITH-NATIVE-002 — 2026-12-12

- Targeted verification PASS: pinned Rust 1.100.0 MSVC fmt; offline locked `cargo check -j 1 -p agent_ui`; focused `cargo test --offline --locked -j 1 -p agent_ui --lib orbit_management` with 5 passed in 2m23s; offline locked Clippy for `agent_ui` (11.72s); offline locked `cargo check -j 1 -p zed --bin orbit` (16.35s); `git diff --check`.
- No 109-test regression rerun, release compilation, resource audit or executable launch. Existing verification debt and baseline artifact are preserved.
- Next implementation task: AGENT-RUNTIME-001 bounded event/store bridge for registry, gateway, queue, permission and lifecycle snapshots, followed by native runtime navigation verification.

## MONOLITH-NATIVE-001 — 2026-12-12

- Targeted development verification PASS: pinned Rust 1.100.0 MSVC `cargo fmt -p agent_ui -- --check`; offline locked `cargo check -j 1 -p agent_ui`; offline locked `cargo clippy -j 1 -p agent_ui`; offline locked `cargo check -j 1 -p zed --bin orbit`; `git diff --check`.
- Existing 109-test regression evidence is reused because no domain implementation changed. No release compilation, application launch, resource audit or repeated startup safety audit was performed.
- Native release remains `DEFERRED_MILESTONE`; the prior LLVM allocation failure and runtime/event-bridge debt are preserved. Next implementation step is typed event/store wiring and route boundaries, followed by targeted runtime verification under the existing safety gate.

## CORE-002-NATIVE — 2026-12-12

- Development verification PASS: `cargo fmt -p zed -- --check`; pinned offline `cargo check --locked -j 1 -p zed --bin orbit`; pinned offline Clippy for `zed --bin orbit`.
- No release compilation or launch. Existing 109 tests are reused because the change is limited to Orbit system window identity and no test-sensitive behavior changed.
- Next product task: implement the native Orbit shell/read-model/event bridge around existing `workspace`, `project`, `editor`, `terminal_view`, `command_palette` and `agent_ui` surfaces; keep safety and permission boundaries explicit.

## M0-HOME-003-FINAL-BUILD — Gate 1 recheck — 2026-12-12

- Gate 1 failed: RAM 5.50 GiB available and commit headroom 12.33 GiB remain below provisional 8/24 GiB targets. Disk passes at C: 81.20 GiB and D: 121.85 GiB free.
- Pagefile is currently C: 9,728 MiB allocated with 16 MiB current/peak usage, automatic management reported false, and no finite maximum confirmed. WSL/Docker is stopped.
- Do not run the queued release command yet; previous LLVM allocation failure plus insufficient memory/commit headroom is the exact blocker. No Cargo build or retry was performed.

## M0-HOME-003-RESOURCE-RECHECK — 2026-12-12

- Read-only resource recheck: RAM available 3.36 GiB; commit 24.21/27.74 GiB; commit headroom 3.53 GiB; pagefile C: 12,614 MiB allocated, 2,287 MiB used, Windows automatic management enabled.
- Disk improved on C: from 6.56 to 80.97 GiB free; D: is 121.87 GiB free versus 127.8 GiB previously. C:/D: satisfy the provisional disk thresholds, but memory does not.
- `vmmemWSL` is about 5.4 GiB private / 1.37 GiB working set. The pinned release retry remains `BLOCKED_RESOURCE` after the previous LLVM allocation failure; no Cargo command was run in this recheck.
- Keep the exact queued command unchanged and wait for Owner approval: `cargo +1.100.0-x86_64-pc-windows-msvc --config .cargo/bundle-config.toml build --release --package zed --bin orbit --target x86_64-pc-windows-msvc --locked -j 1`.

## M0-HOME-003-SAFETY-CLOSURE — 2026-12-12

- Regression command: `cargo +1.100.0-x86_64-pc-windows-msvc test --offline --locked -j 1 -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -p paths -p release_channel -p http_client`; 109 tests passed, 0 failed, doc-tests 0.
- Fmt command passed. Targeted Clippy passed for affected crates with `--all-targets`; `cargo ... clippy --offline --locked -j 1 -p project --lib -p zed --bin orbit` also passed after the final source gate.
- Profile comparison: A is the existing upstream release/bundle profile (`opt-level=z`, package opt-level 3, thin LTO, `zed codegen-units=1`): maximum cache reuse and release fidelity, highest LLVM memory risk. B is upstream dev (`incremental=true`, `codegen-units=16`, limited debug): lower peak memory and faster iteration, but separate debug artifacts and not a release baseline. C would be a separate owner-approved constrained profile: potentially lower peak memory but separate cache/rebuild and changed optimization semantics; no profile or flag was created here.
- Recommendation: choose A only after resource headroom is restored; if LLVM fails again, stop and obtain Owner approval for C. Exact proposed command from `native/` in x64 DevCmd: `cargo +1.100.0-x86_64-pc-windows-msvc --config .cargo/bundle-config.toml build --release --package zed --bin orbit --target x86_64-pc-windows-msvc --locked -j 1`.
- No full native release build or executable launch was performed in this closure task; existing `zed.exe` remains the preserved baseline and `orbit.exe` remains absent.

## STORE-001 — 2026-12-13

- Targeted verification passed from `native/`: `cargo +1.100.0-x86_64-pc-windows-msvc test --offline --locked -j 1 -p orbit_store -p orbit_agent` (92 tests), `cargo ... fmt --all -- --check`, targeted `cargo ... clippy --offline --locked -j 1 -p orbit_store -p orbit_agent --all-targets -- -D warnings`, and `cargo ... check --offline --locked -j 1 --bin orbit`.
- The store crate reuses the pinned workspace `sqlez`; no new external dependency, native release build, executable launch or credential access occurred. `native/Cargo.lock` current SHA-256 is `87190c167bae0d97e88ca929bed7859d265f39f2f91e787a85c7d929a49cab79`.
- Next queue item: `TOOL-RUNTIME-001`; before any release build, add/approve crash-interruption and cross-process ownership verification for the remaining STORE-001 debt.

## M0-HOME-003-RESOURCE-FIX — 2026-12-12

- Pinned Rust 1.100.0 MSVC. fmt --check trong phạm vi sửa và cargo check -p zed --bin orbit -p cli --bin cli --locked --offline -j 1 PASS (exit 0, 4m45s). Lần kiểm tra ban đầu đọc đồ thị trước khi thêm orbit_core vào copilot. Đã kiểm tra lại sau khi cập nhật manifest. Chưa chạy lại clippy.
- Test domain 101, paths 6, release_channel 1, http_client --test orbit_offline 1 đều PASS. Không suy ra hành vi của toàn ứng dụng từ các test này.
- BUILD bị chặn. Lỗi trước tại rustc/LLVM codegen binary orbit, Allocation failed, 0xc0000409. Không có lỗi link.exe được ghi nhận. Giữ opt-level=z, thin LTO, codegen-units=1, debuginfo=1 và cache D:. Không có lần retry, thời lượng hay peak release mới.
- Ngưỡng đề xuất cho lần thử sau (GiB, không bảo đảm build thành công) là commit còn ≥10, RAM còn ≥6, C còn ≥8 và D còn ≥25. Theo dõi mỗi 10 giây, ngắt riêng Cargo bằng Ctrl+C nếu commit còn <2, RAM còn <0,5 kéo dài hai mẫu, C còn <3 hoặc D còn <10. Đo lại sau khi giảm tải nền. Chỉ chạy khi đóng các mục startup-critical trong VERIFICATION_DEBT.
- Lệnh chờ từ native/ trong x64 DevCmd là `cargo +1.100.0-x86_64-pc-windows-msvc --config .cargo/bundle-config.toml build --release --package zed --bin orbit --target x86_64-pc-windows-msvc --locked -j 1`. Sau đó xác minh PE, hash, provenance và hai tệp ConPTY cạnh orbit.exe. Chưa cho phép launch.

## M0-HOME-003 current result — 2026-12-12

| Item | Exact evidence | Result | Status |
| :--- | :--- | :--- | :--- |
| M0-HOME-003-SAFETY | Orbit identity, path validation, credential/IPC namespace, startup policy gates | Targeted source/check/test/clippy PASS | PASS_WITH_RUNTIME_DEBT |
| M0-HOME-003-CONPTY | Official Microsoft package + host extraction probe | `conpty.dll` and `OpenConsole.exe` copied to debug target | PASS |
| M0-HOME-003-DOMAIN | Existing four-crate suite plus new safety test | 99 existing + 1 new; all PASS | PASS |
| M0-HOME-003-BUILD | Pinned release command, package `zed`, binary `orbit`, x64, bundle config, `--locked -j 1` | LLVM out-of-memory; status `0xc0000409` | BLOCKED_RESOURCE |
| M0-HOME-003-ARTIFACT | Release output inspection | `orbit.exe` absent; verified `zed.exe` hash unchanged | BLOCKED |
| M0-HOME-003-LAUNCH | Application launch | Not performed | GATED |

## M0-HOME-002 current result

| Item | Exact evidence | Result | Status |
| :--- | :--- | :--- | :--- |
| M0-HOME-002-GATE1 | x64 DevCmd, MSVC 14.44.35207, matching Spectre x64, strict fixture, C++ link | All required probes exit 0 | PASS |
| M0-HOME-002-BUILD | Pinned Rust 1.100.0 MSVC, bundle config, `zed`, release, x64, `--locked -j 1` | exit code 0; `159m 16s` | PASS |
| M0-HOME-002-ARTIFACT | `native/target/x86_64-pc-windows-msvc/release/zed.exe`; PE headers; SHA-256 | x64 Windows GUI; hash recorded | PASS |
| M0-HOME-002-INTEGRITY | Cargo.lock hash and source diff check | unchanged / PASS | PASS |
| M0-HOME-003 | First launch and startup safety | Not started; no app launch | NEXT |

## M0-HOME-001-SPECTRE-FIX current result

| Item | Evidence | Result | Status |
| :--- | :--- | :--- | :--- |
| SPECTRE-ROOT-CAUSE | DevCmd variables + filesystem + crate build.rs | Toolset 14.44.35207 correct; `lib\spectre\x64` missing | CONFIRMED |
| SPECTRE-COMPONENT-ID | Official version-specific component candidate | `Microsoft.VisualStudio.Component.VC.14.44.17.14.x86.x64.Spectre` | OWNER_ACTION |
| SPECTRE-REPAIR | VS setup modify, exact component, non-elevated | Exit 1; no files added | BLOCKED_OWNER_UAC |
| SPECTRE-FIXTURE | `msvc_spectre_libs` 0.1.3, feature `error` | Expected failure reproduced | FAIL_PENDING_FIX |
| M0-HOME-002 | Pinned release build | Not started | BLOCKED |

## M0-HOME-001-FINAL current verification

| Item | Evidence | Result | Status |
| :--- | :--- | :--- | :--- |
| M0-HOME-001-FINAL-VS | `vswhere` complete VS 17.14.45, x64 DevCmd | MSVC/SDK tools resolved | PASS |
| M0-HOME-001-FINAL-CMAKE | `cmake --version`, `ninja --version`, CMake Ninja fixture | Configure and build exit 0 | PASS |
| M0-HOME-001-FINAL-SPECTRE-METADATA | `vswhere -requires Microsoft.VisualStudio.Component.VC.Runtimes.x86.x64.Spectre` | Installer metadata reports component | PASS_WITH_CONFLICT |
| M0-HOME-001-FINAL-SPECTRE-LINK | `msvc_spectre_libs` 0.1.3 with feature `error` | Missing `lib\spectre\x64`; build exit 1 | BLOCKED |
| M0-HOME-001-FINAL-RESOURCES | RAM/pagefile/volume/cache/target audit | D: preferred; low RAM headroom | PASS_WITH_RISK |
| M0-HOME-001-FINAL-INTEGRITY | Cargo.lock and source inventory | Lock hash unchanged | PASS |
| M0-HOME-001-FINAL-OVERALL | All required native prerequisites | Spectre payload unresolved; app build not run | BLOCKED_SPECTRE_RUNTIME |

## HOME-MODE-001 current verification

| Item | Exact command/evidence | Result | Status |
| :--- | :--- | :--- | :--- |
| HOME-MODE-001-SOURCE | Handoff inventory, scoped file existence, manifest hashes, lock hash | Four Orbit crates/modules/tests present; lock hash unchanged | PASS |
| M0-HOME-001-FIX-RUST | `rustup component/target list --installed --toolchain 1.100.0-x86_64-pc-windows-msvc` | rustfmt, clippy, rust-analyzer, rust-src and all three targets installed | PASS |
| M0-HOME-001-FIX-PROBE | Isolated VS DevCmd C/C++/resource/Rust probes | All probes exit 0 | PASS |
| M0-HOME-001-FIX-METADATA | `cargo +1.100.0-x86_64-pc-windows-msvc metadata --no-deps --locked` | Exit 0 | PASS |
| M0-HOME-001-FIX-FMT | Targeted four-crate `cargo fmt -- --check` | Exit 0 | PASS |
| M0-HOME-001-FIX-CHECK | Targeted four-crate MSVC `cargo check --locked -j 2` | Exit 0 after scoped `history_len` fix | PASS |
| M0-HOME-001-FIX-TEST | Targeted four-crate MSVC `cargo test --locked -j 2` | 99 pass; 0 fail/ignored; doc-tests 0 | PASS |
| M0-HOME-001-FIX-CLIPPY | Targeted four-crate MSVC `cargo clippy --all-targets --locked -j 2` | Exit 0 after scoped gateway/test fixes | PASS |
| M0-HOME-001-FIX-CMAKE | VS Installer component query | CMake component still absent; installer exit 1 | BLOCKED_OWNER_ELEVATION |
| M0-HOME-001-FIX-SPECTRE | VS Installer component query | Spectre component still absent; installer exit 1 | BLOCKED_OWNER_ELEVATION |
| HOME-MODE-001-OVERALL | Full development reactivation | Domain verification complete; native app build intentionally not run; prerequisites incomplete | PARTIAL |

## UI-007 browser and runtime verification debt

| Item | Scope | Required evidence | Status |
|---|---|---|---|
| UI-007-CONVERSATION | Agent panel | follow-up history, tool activity disclosure, new/resume/stop/retry and draft persistence | DEFERRED_HOME |
| UI-007-MODES | Conversation modes | Ask/Agent/Plan/Queue, Agent default, Queue optional | DEFERRED_HOME |
| UI-007-REVIEW | Change review | synthetic diff, additions/deletions, origin, editor open, scoped Undo, no commit/push implication | DEFERRED_HOME |
| UI-007-CLI | Architecture contract | IDE/CLI shared runtime/store/permissions/scheduler and command semantics | DEFERRED_HOME |
| UI-007-BROWSER | Approved prototype QA | narrow widths, keyboard, EN/VI, reduced motion, a11y and console | DEFERRED_HOME |

Static evidence: `node --check` for 9 prototype JS files returned 0 failures. No executable prototype regression suite was found; this does not close UI/runtime verification debt.

## UI-006 browser verification debt

| Item | Scope | Required evidence | Status |
|---|---|---|---|
| UI-006-SIDEBAR | Agent sidebar | composer primary/overflow, compact tabs/toolbar, timeline spacing, progressive checkpoint details, narrow widths | DEFERRED_HOME |
| UI-006-KEYBOARD | Keyboard/accessibility | overflow focus, submit path, focus order, accessible labels, EN/VI | DEFERRED_HOME |
| UI-006-ORB | Orb companion | all 8 state transitions, local GIF load, static fallback, reduced motion, hidden document | DEFERRED_HOME |
| UI-006-BROWSER | Approved prototype QA | interaction, visual, tooltip collision and console audit | DEFERRED_HOME |

Static evidence: `node --check` for 9 prototype JS files returned 0 failures. No executable prototype regression suite was found; this does not close browser debt.

## HOME-HANDOFF-001 execution order

| Order | Gate | Required evidence | Status |
|---|---|---|---|
| 1 | Source integrity/reconciliation | Reconcile inventory, provenance, hashes, generated material and owner authorization | DEFERRED_HOME |
| 2 | M0-HOME-001-FIX | Resolve environment/source prerequisites and rerun gate | DEFERRED_HOME |
| 3 | Domain compilation/regression | Compile four Orbit crates; run existing 71-test baseline and all prepared regressions | DEFERRED_HOME |
| 4 | Prototype browser QA | Run approved prototype QA only under owner/company authorization | DEFERRED_HOME |
| 5 | M0-HOME-002 native baseline build | Build pinned native baseline without inferring from domain tests | DEFERRED_HOME |
| 6 | M0-HOME-003 startup safety | Verify Orbit identity, local-first restrictions and outbound boundaries | DEFERRED_HOME |
| 7 | M0-HOME-004 isolated first launch | Verify isolated data/credential namespace and no unintended migration | DEFERRED_HOME |
| 8 | CORE-002 and Agent Integration | Native UI bridge, lifecycle, persistence, permission and runtime acceptance | DEFERRED_HOME |

No transfer/upload/archive/synchronization step is authorized by this queue.

## NATIVE-UI-MAPPING-001 queue delta

| Order | Scope | Exact acceptance | Dependency | Status |
|---|---|---|---|---|
| 1 | Native baseline/startup safety | M0 identity/local-first gates pass | HOME_MODE prerequisites | DEFERRED_HOME |
| 2 | GPUI shell/routes/overlays | 9 routes + palette/notifications, focus/a11y, frozen tokens | Order 1 | DEFERRED_HOME |
| 3 | Preserved native surfaces | Editor, terminal, project, Git, LSP remain functional | Order 2 | DEFERRED_HOME |
| 4 | Orbit views/bridge | modes, Agent, Orb, model, observatory, queue, providers, Skills/MCP | Orders 2–3 + domain APIs | DEFERRED_HOME |
| 5 | Safety/runtime | bounded snapshots, restart/reconciliation, EN/VI/reduced motion, no direct execution | Orders 1–4 | DEFERRED_HOME |

Exact pending targets: `native_routes_9_are_reachable`; `command_palette_restores_focus`; `notification_center_deduplicates_and_preserves_errors`; `workspace_modes_preserve_project_layout`; `native_editor_terminal_git_lsp_regression`; `orbit_views_consume_bounded_read_models`; `gpui_bridge_rejects_stale_duplicate_events`; `en_vi_and_reduced_motion_native`; `orb_state_mapping_has_static_fallback`; `native_startup_safety_and_no_unexpected_network`. Chưa test nào được chạy hoặc nâng thành PASS.

## AGENT-INTEGRATION-DESIGN-001 verification order

| Order | Dependency | Verification scope | Status |
| :--- | :--- | :--- | :--- |
| 1 | Existing 71-test domain baseline and DOMAIN-REVIEW-001-FIX tests | Compile current four Orbit crates and run existing/new domain suites | DEFERRED_HOME |
| 2 | `AgentSessionDriver` + `ContextProvider` + `ModelRouter` | Context selection, model routing, failover and replacement-context reconstruction | DEFERRED_HOME |
| 3 | `DurableExecutionStore` | Intent-before-side-effect, journal/reservation transaction, restart and single-active-task recovery | DEFERRED_HOME |
| 4 | `ToolExecutor` + permission dispatch bridge | Approval revalidation, journal lifecycle, cancellation and unknown tool outcome | DEFERRED_HOME |
| 5 | `UiEventSink` + native adapters | GPUI/background event handoff, Windows target validation, terminal/MCP boundaries and runtime scenarios | DEFERRED_HOME |

## AGENT-INTEGRATION-DESIGN-001 HOME_MODE scenarios

| ID | Scenario | Dependency | Status |
| :--- | :--- | :--- | :--- |
| AGENT-001 | Successful task without tools | 1–3 | DEFERRED_HOME |
| AGENT-002 | Successful task with approved tool execution | 3–4 | DEFERRED_HOME |
| AGENT-003 | Denied or expired approval | 4 | DEFERRED_HOME |
| AGENT-004 | Rate limit and safe zero-cost model failover | 1–3 | DEFERRED_HOME |
| AGENT-005 | No eligible zero-cost model | 1–2 | DEFERRED_HOME |
| AGENT-006 | Insufficient mandatory context budget | 1–2 | DEFERRED_HOME |
| AGENT-007 | Cancellation during stream/tool execution | 3–5 | DEFERRED_HOME |
| AGENT-008 | Unknown tool outcome and reconciliation | 3–4 | DEFERRED_HOME |
| AGENT-009 | Crash and restart recovery | 3–5 | DEFERRED_HOME |
| AGENT-010 | Duplicate/stale events and capacity exhaustion | 1, 3–5 | DEFERRED_HOME |

## DOMAIN-REVIEW-001 consolidated register

## DOMAIN-REVIEW-001-FIX verification delta

| Item | Exact pending tests | Status |
| :--- | :--- | :--- |
| DOMAIN-REVIEW-001-FIX-CONTEXT | `mandatory_context_may_exceed_category_quota_within_global_budget`; `mandatory_context_still_rejects_global_budget_overflow` | DEFERRED_HOME |
| DOMAIN-REVIEW-001-FIX-GATEWAY | `provider_rejection_removes_request_and_reservation`; `provider_transport_preserves_unknown_reservation`; `dispatch_rejects_duplicate_and_capacity_before_provider_start`; `event_capacity_rejects_new_events_without_eviction` | DEFERRED_HOME |

### Historical evidence

| Item | Evidence | Status |
| :--- | :--- | :--- |
| REBUILD-004-BASELINE | 71 behavioral tests across the four Orbit domain crates, previously recorded as pass | VERIFIED-HISTORICAL; do not extend to current uncompiled changes |

### Implementation blockers before verification

| Order | Dependency | Scope | Status |
| :--- | :--- | :--- | :--- |
| 1 | Verify required/category accounting fix | `orbit_agent/src/context.rs:641-650` | DEFERRED_HOME |
| 2 | Integrate permission revalidation at dispatch and invalidate approvals on restart | `orbit_agent` coordinator/gateway/tool boundary | NOT_IMPLEMENTED |
| 3 | Record reservation/intent before provider side effect and bound gateway state | `orbit_agent/src/gateway.rs:220-244`, `:132-134` | NOT_IMPLEMENTED |
| 4 | Add explicit local MCP/network capability policy and target validation | `orbit_core` + execution adapters | NOT_IMPLEMENTED |

### HOME_MODE execution order

1. Resolve items 1–4 above and preserve the existing 71-test baseline.
2. Run `cargo check -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked`.
3. Run the named context and tool tests from `VERIFICATION_DEBT.md`, then the full `cargo test -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent --locked` suite.
4. Run targeted `cargo fmt ... -- --check` and clippy after compile/test; only then run native persistence/execution-boundary tests.

### Newly prepared tests pending HOME_MODE

| Suite | Exact test names | Dependency | Status |
| :--- | :--- | :--- | :--- |
| Context | `budget_reserves_output_and_safety_margin_without_truncation`; `budget_rejects_checked_arithmetic_overflow`; `deduplication_keeps_distinct_revisions_and_order_is_deterministic`; `unresolved_tool_result_is_required_and_untrusted`; `handoff_reconstructs_checkpoint_for_smaller_replacement_context`; `optimization_preserves_mandatory_context_and_tracks_savings`; `unchanged_reference_is_reused_only_for_matching_revision`; `model_failover_recalculates_bounded_category_budget`; `session_history_is_bounded_and_zero_budget_keeps_required_error` | Context defect resolution, compile | DEFERRED_HOME |
| Tool permissions | `unknown_and_missing_policy_default_to_safe_decisions`; `permission_is_scoped_to_task_workspace_and_kind`; `scoped_sensitive_action_requires_explicit_approval`; `approval_is_bound_once_and_rejects_replay_expiry_and_mismatch`; `policy_cancellation_unknown_outcome_and_untrusted_content_override_approval`; `capacities_bound_permission_approval_and_audit_state` | Permission integration, compile | DEFERRED_HOME |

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

## STORE-DESIGN-001 verification debt

| Item | Scope | Exact evidence/test | Expected result | Status |
| :--- | :--- | :--- | :--- | :--- |
| STORE-DESIGN-ROUNDTRIP | Future `orbit_store` adapter | HOME_MODE integration fixture | All durable domain records round-trip with stable identities | DEFERRED_HOME |
| STORE-DESIGN-TRANSACTION | Store transaction boundary | HOME_MODE rollback/interrupted-write test | Failed transaction leaves no dispatchable intent | DEFERRED_HOME |
| STORE-DESIGN-RECOVERY | Restart task/journal/reservation restore | HOME_MODE crash-recovery harness | Unknown effects/reservations reconcile; no automatic replay | DEFERRED_HOME |
| STORE-DESIGN-SCHEMA | Store migrations/versioning | HOME_MODE migration fixture | Compatible migration succeeds; incompatible version fails closed | DEFERRED_HOME |
| STORE-DESIGN-CORRUPTION | Corrupt/truncated DB | HOME_MODE corruption fixture | Dispatch disabled; source preserved; no empty replacement claimed as recovery | DEFERRED_HOME |
| STORE-DESIGN-SECURITY | Approvals/retention/credentials | HOME_MODE security fixture | Approvals invalidated; bounds enforced; credentials isolated/no secrets persisted | DEFERRED_HOME |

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
- UI-007 latest static evidence: node --check passed for 11 prototype JS files; prototype/tests/ui007_regression.js passed 5 checks. Browser/runtime debt remains open.
- UI-008-CODE-REVIEW | DEFERRED_HOME | Verify changed-file navigation, unified/side-by-side, status grouping, origin ownership, scoped/conflicting undo, execution log, staged separation and explicit commit confirmation in approved browser/native environment.
- UI-009-CLI | DEFERRED_HOME | Verify interactive/non-interactive command contracts, stdout/stderr, exit codes, TTY width/Unicode fallback, Ctrl+C/EOF, headless approval denial and IDE/CLI handoff against the shared runtime.
- Latest static result: 12 JS syntax checks passed; UI-007/UI-008 regression passed 10 checks; UI-009 CLI preview passed 6 checks. HOME_MODE CLI/runtime verification remains open.
- UI-010-CONTEXT-CONTROLS | DEFERRED_HOME | Verify context window/category accounting, mandatory preservation, revision references, smaller-model warning and provider usage separation in native/browser runtime.
- UI-010-PERMISSION-CONTROLS | DEFERRED_HOME | Verify Allow/RequireApproval/Deny, approval expiry/replay/mismatch, cancellation pending, OutcomeUnknown reconciliation and sequential-slot preservation against existing domain APIs.
- Latest static result: 13 JS syntax checks passed; UI-007/UI-008 passed 10 checks, UI-009 passed 6 and UI-010 passed 13. HOME_MODE execution remains required.
- UI-010-HOTFIX-BROWSER | DEFERRED_HOME | Execute the full viewport/DPI/taskbar/zoom/terminal/conversation/multiline/EN-VI matrix; confirm composer and send button remain visible and no Notification/DND controls appear in Agent workspace.
- Latest static result: 14 JS syntax checks passed; UI-007/UI-008 10, UI-009 6, UI-010 context 13 and hotfix layout 7 checks passed. HOME_MODE browser matrix remains required.
- UI-011-VISUAL-APPROVAL | DEFERRED_HOME | Owner visual review of Monolith v2.0 at approved viewport/DPI/responsive matrix; confirm all UI-006–UI-010 functionality and no dashboard/blur/overflow regressions before Design Freeze.
- Latest static result: 15 JS syntax checks passed; UI-007/UI-008 10, UI-009 6, UI-010 context 13, hotfix 7 and UI-011 visual-system 12 checks passed. UI-011 visual approval remains DEFERRED_HOME.
- UI-011-STRUCTURE | DEFERRED_HOME | Validate conversation-dominant hierarchy, overflow control discoverability, plan/tool activity density, changed-files review, composer visibility and notification settings placement against actual interface.
- UI-011 final static evidence: 15 JS syntax checks and 48 prototype regression checks passed; owner/browser/native review remains DEFERRED_HOME.
- UI-011-FIX browser evidence: Playwright MCP đã xác minh local Live Server tại 1280x720, 1440x900, 1920x1080; đã sửa Orb inline positioning và xác nhận composer/status, notification/DND, reduced motion, console 0 error. Còn DPI/font scaling, taskbar/zoom, 9 routes/overlays, EN/VI visual audit và owner approval.
- UI-011-FIX-02-ORB | PARTIAL | Dedicated 42px flex row and static Orb placement verified by Playwright with zero adjacent-control intersections; 8 targeted checks pass. Narrow resize drag completion, zoom/DPI/taskbar, long EN/VI labels and owner visual approval remain deferred.
- UI-011-FIX-03-RESIZE | PARTIAL | Pointer-driven sidebar/Agent/bottom splitters verified with real Playwright mouse interactions at 1280x720, 1440x900, 1920x1080; min/max, outside release, double-click reset, persistence, mode switch and hide/show covered. 13 targeted checks pass; DPI/zoom/taskbar, full route audit, owner approval and native validation remain deferred.
- UI-011-FIX-04-ADAPTIVE | PARTIAL | Agent panel drag sequence reached 260/300/360/420/500/600px; narrow composer uses accessible mode select and wrapped controls/files, wide composer retains segmented modes. 13 targeted checks pass; DPI/zoom/taskbar, full route audit, owner approval and native validation remain deferred.
- IDE-CORE-001-IDE-BASELINE | DEFERRED_HOME | Execute in dependency order: native compile/startup → workspace/project restore → filesystem/save/buffer/tabs/splits → editor/search/keymap → terminal/Problems → Git → LSP → debugger/extensions/settings → Orbit context/permission bridge. Record exact acceptance test names and keep prototype synthetic evidence separate.
- IDE-CORE-002-PREVIEW | PARTIAL | Prototype implementation and Playwright evidence complete; run `ide_core_002_preview.js` plus the 94 existing checks in OFFICE_MODE. HOME_MODE must execute native workspace/project/editor tests before any real filesystem or permission integration is accepted.
- UI-011-FIX-UX | DEFERRED_HOME | Owner/browser review of Agents hierarchy, 30–32% panel sizing, composer mode/model/send/stop, plan/tool inline density, context chip removal, safe review/undo, Orb placement and all prior UI functionality.

## TOOL-RUNTIME-001 HOME_MODE queue

1. Re-run the bounded Orbit tool regression with pinned Rust 1.100.0 MSVC when source changes; retain `cargo test --offline --locked -j 1 -p orbit_store -p orbit_agent` as the focused gate.
2. Keep native command/file effects behind workspace, permission, durable-intent and revision checks; do not infer OS sandboxing from these in-process fixtures.
3. Next item: `REVIEW-001` — local Git/diff review, user-change attribution, safe accept/reject and conflict-aware undo; no reset/clean/remote operations.
4. Open debt before native release: dirty-buffer/editor bridge, LSP activation/diagnostics, symlink privilege fixture, cross-process ownership and full review UI.

## REVIEW-001 HOME_MODE queue

1. Preserve the typed change ledger and exact-revision reject boundary; no reset/clean/remote operation.
2. Next item after owner review: `SKILLS-MCP-001` — bounded local skill/MCP capability registry with explicit activation and fail-closed unknown servers.
3. Keep open: native dirty-buffer/user-origin integration, Git fixture/helper audit, hunk diff model/UI, durable review restore and undo for non-added files.

## ORBIT-MASTER-REVIEW-001 HOME_MODE queue

1. `SKILLS-MCP-001` is not implemented in the current repository; do not infer it from upstream Zed MCP/UI code.
2. Next concrete product task: implement and verify Orbit-owned durable journal/checkpoint/quota/review restoration plus an isolated process-interruption harness, without release build or launch.
3. Then connect native dirty-buffer revision checks before re-enabling any Agent file mutation against open buffers.
4. Keep Agent command execution `Unavailable` until an approved OS-backed sandbox exists; explicit user terminal functionality remains outside this Orbit tool boundary.
5. Historical `agent_ui` result remains `165/615 PASS, 450 FAIL`, classified as environment/fixture debt; no claim that representative tests resolve the full suite.
## IDE-CORE-003 HOME_MODE queue

1. Reconcile source inventory and preserve synthetic-only boundary.
2. Run native metadata/compile and existing 71-test Orbit baseline; do not infer editor capability from prototype checks.
3. Execute IDE-CORE-003 native editor acceptance in dependency order: Zed editor/language/theme/settings integration, real buffer/input/clipboard, diagnostics/LSP, Git gutter/blame, folding and symbols, then settings restore and performance.
4. Run browser acceptance for IME/clipboard, real zoom/DPI/taskbar, 1280x720/1440x900/1920x1080, narrow Agent focus, all routes/overlays and owner visual review.
5. Record exact failures and close only evidence-backed entries; keep native/runtime and Design Freeze debt open otherwise.
## AGENT-RUNTIME-001 — 2026-12-13

- Targeted verification PASS: pinned Rust 1.100.0 MSVC `cargo fmt --all -- --check`; offline locked four-crate regression (`orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent`) with 111 tests passed; focused `agent_ui::orbit_management` 5/5 passed; targeted Clippy for `orbit_agent` and `agent_ui` with `-D warnings`; `cargo check --offline --locked -j 1 -p zed --bin orbit`; `git diff --check`.
- Unfiltered `agent_ui --lib` was observed at 165/615 passed and 450 failed in unrelated Zed fixture/runtime tests; retained as `BLOCKED_ENVIRONMENT`, not converted to a PASS claim.
- No release compilation, executable launch, provider network call, real tool/MCP/shell execution, or durable restart test.
- Next queue item: AGENT-RUNTIME-002 — worker lifecycle, bounded async adapter and controlled CLI/GPUI subscriptions; preserve synthetic fixtures and no-side-effect gate.

## AGENT-RUNTIME-002 — 2026-12-13

- Targeted verification PASS: pinned Rust 1.100.0 MSVC fmt; offline locked four-crate regression with 118 tests passed; focused `agent_ui::orbit_management` 5/5 passed; targeted Clippy `orbit_agent`/`agent_ui` with `-D warnings`; `cargo check --offline --locked -j 1 -p zed --bin orbit`; `git diff --check`.
- Existing unfiltered `agent_ui --lib` remains `BLOCKED_ENVIRONMENT` at 165/615 passed and 450 failed. Three representative failures all stop at missing `settings/default.json` in `crates/util/src/util.rs:656`; no Orbit regression was observed in those samples.
- No release compilation, executable launch, real provider request, shell/MCP/file executor or durable restart test.
- Next queue item: `GATEWAY-001` — real provider gateway integration behind the same fail-closed injection and Zero Cost Lock boundaries.

## GATEWAY-001 — 2026-12-13

- Provider implementation verification PASS_WITH_LIVE_INFERENCE_NOT_RUN: Groq/OpenRouter adapters use the pinned workspace `http_client` and `open_ai` SSE parser; official Groq Chat Completions and OpenRouter SSE compatibility were reviewed before implementation ([Groq API Reference](https://console.groq.com/docs/api-reference), [OpenRouter support](https://openrouter.ai/support/)).
- Deterministic provider fixtures: 7/7 PASS, including auth redaction, request serialization, unicode/multiple SSE events, usage, 401/403/429/5xx classification, incomplete/malformed/oversized stream, destination policy, no-follow/timeout metadata, Zero Cost Lock, background worker delivery and cancellation.
- Regression verification: 125 tests PASS across `orbit_core`, `orbit_models`, `orbit_tasks`, `orbit_agent`; `cargo fmt --all -- --check`, targeted Clippy `orbit_agent -D warnings` and `cargo check --offline --locked -j 1 -p zed --bin orbit` PASS.
- No release compilation, executable launch, live provider call, Zed credential access, tool/MCP/shell execution or durable persistence work. Live status remains `LIVE_INFERENCE_NOT_RUN`.
- Next queue item after owner acceptance: `STORE-001` for durable Orbit-scoped credentials and restart recovery; no automatic paid fallback or overage path.
# ORBIT-PRE-RELEASE-002 - 2026-12-16

- Targeted development verification passed for the scoped diagnostics bridge and runtime event-drain API: offline locked check, `orbit_agent` 60/60, fmt, Clippy `-D warnings`, isolated CLI help/status/ask and `git diff --check`.
- Keep release compilation/package/signing deferred. Preserve `native/target` caches and the pinned Rust 1.100.0 MSVC configuration.
- Queue next: native diff/review artifact integration using existing `buffer_diff` infrastructure, continuous GPUI event subscription, full CLI approval/streaming/recovery matrix, live provider/MCP only after explicit policy/fixture approval, and bounded root-cause diagnosis of the existing `agent_ui` hang.

# ORBIT-PRE-RELEASE-003 - 2026-12-16

# ORBIT-CORE-ACCEPTANCE-001 - 2026-12-16

# NATIVE-REVIEW-CLOSURE-001 - 2026-12-16

## NATIVE-REVIEW-CLOSURE-001 RESUME - 2026-12-17

- Completed the deterministic disposable worker fixture: actual Agent create/edit mutations, native diff deployment, review entity Accept/Reject and durable restart restoration are verified; fixture `1/1` and Orbit regression `169/169` pass.
- Keep `NATIVE_REVIEW_PARTIAL`: the remaining queue item is a safe GPUI/native executable harness that proves real mouse clicks, dirty-buffer/user-edit conflict and rename/delete presentation. Do not substitute direct entity calls for click evidence.
- Preserve pinned Rust 1.100.0 MSVC, offline locked cache and no release build/package/signing until that acceptance evidence is available.

- Final debug build command: `cargo +1.100.0-x86_64-pc-windows-msvc build --offline --locked -j 1 -p zed --bin orbit` — exit 0, 2m33s. Companion `cli` build also passed so native startup could resolve `cli.exe`.
- Artifact: `native/target/debug/orbit.exe`, SHA-256 `86e39a893a38e056960c21170c2c253f9a5cd1f07d952bd49bd1a8f5a67ce585`; no release/package/signing action.
- Next queue: owner-assisted deterministic Agent mutation fixture in the running native worker, then actual Review page/diff hunk/control clicks and restart persistence. Keep `NATIVE_REVIEW_PARTIAL` until those interactions are evidenced.

- Targeted typed diagnostics bridge is verified with pinned Rust 1.100.0 MSVC, offline locked tests/check, fmt and Clippy; no native release build is required for this scoped change.
- Preserve the existing debug Orbit artifact/cache and Cargo.lock; do not run release/package/signing for this checkpoint.
- Next queue item remains Orbit-native diff/review integration using the existing `buffer_diff`/GPUI editor infrastructure, followed by disposable native E2E and full CLI lifecycle evidence.

- Final development build and actual Orbit disposable startup completed with pinned Rust 1.100.0 MSVC, offline, locked, `-j 1`; artifact metadata now identifies Orbit Dev. Do not run release/package/signing in this milestone.
- Regression evidence: consolidated `cargo test --offline --locked -j 1 -p orbit_core -p orbit_models -p orbit_tasks -p orbit_agent -p orbit_store` = 169/169; `agent_ui --lib orbit_management` = 5/5; affected check, fmt, Clippy and diff check PASS.
- CLI performance baseline: correct `orbit_cli` artifact measured help 55.42 ms, status 184.29 ms, ask 125.81 ms under disposable profile. Streaming/context/database/cancellation/worker-shutdown latency remains unmeasured.
- Next queue: native diff/review artifact and conflict UI, structured diagnostics/navigation, full CLI lifecycle/command acceptance, approved MCP fixture transport, root-cause diagnosis of the GPUI hang, then final QA review.

## NATIVE-REVIEW-CLOSURE-001 FINAL ACCEPTANCE — 2026-12-18

- Debug build command: `cargo +1.100.0-x86_64-pc-windows-msvc build --offline --locked -j 1 -p zed --bin orbit`; exit `0`. Artifact `native/target/debug/orbit.exe`, 484,429,312 bytes, SHA-256 `14d13cc45f8e4e1c1ec586602206be4f359618ad778d85c6fa5b77be663140ba`, PE `Amd64`, `LargeAddressAware`, `WindowsCui`, version `1.31.0`.
- Newly verified: Orbit regression `169/169`, native review fixture `1/1`, affected check, fmt, Clippy `-D warnings`, diff-check. Disposable native launch reached Restricted Mode and closed gracefully.
- Keep `NATIVE_REVIEW_PARTIAL`: T09 dirty-buffer Review acceptance, clean native Reject, management file navigation and Review Changes interaction in the running executable remain open. Do not release/package/sign or promote startup smoke to review acceptance.
- Next owner action: execute the minimal disposable-profile native Review acceptance with genuine fixture records, including one unsaved-buffer Reject/Undo attempt; preserve Restricted Mode and do not use the normal profile.

## NATIVE-REVIEW-CLOSURE-001 REMAINING GATES — 2026-12-18

- Stop point: T09 is `BLOCKED_BY_OWNER_ASSISTANCE`; no additional build or regression run is authorized while the genuine fixture profile/runtime handoff is unavailable.
- T03 and T06 remain dependency-gated. Do not treat `D:\orbit-native-review-closure-001-profile` as review evidence; it contains only the prior startup smoke profile.
- Owner handoff uses the existing debug artifact and must set `ORBIT_REQUIRE_DISPOSABLE_PROFILE=1`, `ORBIT_PROFILE_MODE=disposable`, explicit `ORBIT_PROFILE`, `--user-data-dir`, and an isolated fixture workspace before Review Changes interaction.

## NATIVE-REVIEW-CLOSURE-001 ACCEPTANCE BLOCKER RESOLUTION — 2026-12-18

- **Stop point:** T09 remains `OPEN` under `NATIVE_REVIEW_PARTIAL`. The production project-buffer API and dirty guard were exercised in the attempted path, but the `NativeBufferBridge` receiver routed through a GPUI task deadlocked the focused fixture at `running 1 test`; the experiment was reverted.
- **Dependency:** do not start T03 or T06, and do not promote startup-only Restricted Mode smoke to review acceptance. Existing regression `169/169` and fixture `1/1` are reused; no new full regression or native build was run.
- **Next action:** requires Owner approval for one supported GPUI fixture scheduler/bridge integration adjustment, or a genuine owner-assisted executable fixture profile. Do not add a second harness, fabricate durable records, bypass the dirty guard, or repeat the same configuration.

## CONTINUOUS PRODUCT DEVELOPMENT HANDOFF — T03/T06 — 2026-12-19

- T03 and T06 are complete in the existing deterministic GPUI fixture: management Review navigation and clean Reject both use actual mouse event dispatch. Focused result: `1 passed, 0 failed`, 617 filtered.
- T09 remains `DEFERRED_PRE_RELEASE_BLOCKER`; no executable Review evidence or release promotion is implied. The prior bridge/scheduler hang remains fixture-path debt only.
- Next approved queue item is Agent Conversation & Streaming Closure. Preserve pinned Rust 1.100.0 MSVC, offline/locked dependencies, existing caches and the known full `agent_ui` hang debt.

## AGENT-CONVERSATION-STREAMING-CLOSURE-001 CHECKPOINT — 2026-12-19

- Backend/runtime verification: `runtime::tests` `17/17` and `worker::tests` `8/8` PASS under pinned offline locked Rust 1.100.0 MSVC. Evidence covers shared runtime behavior only.
- Native conversation stop point: current `AgentPanel` connects Orbit to mode/management/buffer surfaces, while composer/history/stream rendering still belong to inherited ACP `ConversationView`; C04/C09/C20 cannot be promoted from backend evidence.
- The existing UI persistence test exceeded 60 seconds and was stopped. Preserve known-hang debt and do not rerun the full `agent_ui` suite or increase timeouts.
- Queue remains `AGENT_CONVERSATION_STREAMING_PARTIAL`; next implementation requires one approved scoped Orbit conversation UI bridge design before changing AgentPanel/ConversationView ownership. Native Review T09 and executable acceptance remain deferred pre-release blockers.

## 2026-12-19 — FINAL VERIFICATION CHECKPOINT

- Final scoped commands: pinned Rust 1.100.0 MSVC, offline, locked, `-j 1`; `cargo check` for `orbit_agent`, `agent_ui`, `zed --bin orbit`, targeted Clippy `-D warnings`, fmt `--check` and `git diff --check` all exit 0.
- T03/T06 fixture and conversation backend evidence are recorded above; no full release build, executable launch, provider/MCP call or full `agent_ui` rerun was started.
- Next implementation queue requires one approved scoped Orbit conversation UI bridge design; keep `NATIVE_REVIEW_PARTIAL`, `AGENT_CONVERSATION_STREAMING_PARTIAL` and `MVP_PARTIAL` until native acceptance evidence exists.

## 2026-12-19 — ORBIT-FINAL-SPRINT M02 CHECKPOINT

- M02 implementation checkpoint: native Orbit conversation shell now consumes the shared runtime read model/events and uses the existing `MessageEditor`; runtime `17/17`, worker `8/8`, management `5/5`, check/Clippy/fmt/diff-check pass.
- Do not classify M02 as complete: provider-backed stream, context/model controls, tool/approval timeline, native recovery interaction and full agent UI remain open.
- Next independent queue: M03 explicit command execution and CLI lifecycle review; preserve T09 as mandatory pre-release debt and do not start release packaging.

## 2026-12-19 — ORBIT-FINAL-SPRINT M03 CHECKPOINT

- M03 scoped evidence: `orbit_agent` `60/60`, CLI isolated target build exit `0`, disposable `help/status/ask` exit `0`; the shared native IDE artifact was not overwritten.
- Keep M03 `PARTIAL`: interactive CLI lifecycle, ownership conflict/recovery, explicit command approval execution and cancellation/EOF/Ctrl+C acceptance remain open.
- Next independent review may inspect M04 Skills/MCP and M05 provider adapters using deterministic fixtures; live network, credentials and paid fallback remain prohibited by Zero Cost Lock.

## 2026-12-19 — ORBIT-FINAL-SPRINT M04/M05 CHECKPOINT

- M04 deterministic Skills/MCP tests: `23/23`; M05 deterministic provider tests: `7/7`; both run offline/locked with pinned Rust 1.100.0 MSVC.
- Keep live MCP/provider verification NOT_RUN under local-first/Zero Cost Lock. Do not promote deterministic fixtures to live capability or release acceptance.
- Remaining release queue is M06 native product integration, M07 measurement, M08 mandatory debt closure, M09/M10 consolidated acceptance, then conditional M11 packaging.

## 2026-12-19 — T09 DIRTY-BUFFER CLOSURE

- T09 scoped fixture now passes `1/1` with actual unsaved native edit, Reject Button dispatch, Pending preservation, buffer/disk preservation and clean retry after reload.
- Running-executable Native Review remains the next mandatory acceptance gate; do not promote scoped GPUI evidence to release readiness or start packaging solely from this result.
- Consolidated Orbit regression after the guard: `169 passed, 0 failed`; preserve this as current evidence and avoid redundant reruns before the next source change.

## 2026-12-19 — NATIVE DEBUG BUILD CHECKPOINT

- Correct command context is `native/`: `cargo +1.100.0-x86_64-pc-windows-msvc build --offline --locked -j 1 -p zed --bin orbit`; exit `0`, `2m46s`.
- Root-directory invocation previously failed with `LNK2038` because `native/.cargo/config.toml` was not loaded, leaving Rust `/MD` against WebRTC `/MT`; preserve the native working directory for all future builds.
- Debug artifact and assets verified; this does not close release build/package or running-executable Review gates. Do not repeat the failed root-directory command.

- Rebuild both debug clients after the database identity lock revision. Keep CLI output target/orbit-cli-dev separate from target/debug/orbit.exe. Verify exported Review preimages before actual Undo.


## 2026-12-26 — Debug clients
- Native IDE build -p zed --bin orbit and CLI -p orbit_cli --bin orbit --target-dir target/orbit-cli-dev both exit 0 from native with pinned 1.100.0 MSVC --offline --locked -j 1. Child PATH must contain VS CMake 3.31.6. Use long profile paths. Short 8.3 alias rejected.
- Disposable IDE PID 11324 restored session 1 context dirty.txt and completed synthetic Groq response, rendered Review, rejected concurrent CLI exit 1, terminated exit 0. Four-second sample 211542016 bytes WS, 72736768 private bytes, 9.375% of one CPU. Not release performance acceptance.
- Release and packaging NOT_RUN. Recheck production provider authorization, remaining UX and end-to-end evidence before release.

## Final sprint — local portable handoff
- Owner M11 permits portable output and separate CLI identity. No installer, shell/registry actions, upstream bundling/upload script, auto-install, signing or publication. Existing upstream installer-specific blockers above do not apply to this format.
- After M10 only, from native/ with pinned x64 MSVC, run cargo +1.100.0-x86_64-pc-windows-msvc --config .cargo/bundle-config.toml build --release --package zed --bin orbit --target x86_64-pc-windows-msvc --locked -j 1. CLI uses --package orbit_cli --bin orbit --target-dir target/orbit-cli-release instead, with same target/profile. Use distinct ide/ and cli/ directories. Never use baseline zed.exe.
- Check required notices before staging. cargo-about 0.8.2 not found on PATH. Existing license generator would install tooling, so not executed. No release or packaging performed.
