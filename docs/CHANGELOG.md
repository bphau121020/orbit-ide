# Orbit IDE — Changelog

## 2026-12-14 — ORBIT-PRE-RELEASE-001

- Wired Skills discovery/configuration and explicit activation through the shared agent runtime; MCP state is now part of the runtime read model, while policy-disabled transport remains fail-closed.
- Hardened CLI chat routing: supported `/mode`, `/new` and skill activation use runtime commands; unsupported slash commands are reported unavailable and are never submitted as prompts.
- Built the native debug `orbit` binary with pinned Rust 1.100.0 MSVC using `-j 1`, then launched it once with a disposable profile and cleanly closed it. No release build, package or installer was created.
- Verification: 169 pinned offline Orbit tests and 23 Skills/MCP fixtures passed; scoped check/Clippy/fmt/diff checks passed. The known `agent_ui` context-completion test still exceeds 120 seconds and remains open; overall status is `MVP_PARTIAL`.

## 2026-12-14 — SKILLS-MCP-001 + CLI-001

- Added Orbit `SkillRegistry` over the existing Zed `agent_skills` loader with bounded discovery, stable revision identity, explicit activation and untrusted context provenance.
- Added typed MCP registry/lifecycle/tool-call boundary over the existing `context_server` protocol types. Explicit approval, policy-disabled state, safe stdio configuration, schema checks, bounded output and unknown-outcome non-replay are verified; no MCP process or remote transport was enabled.
- Added standalone `orbit_cli` using the shared `AgentRuntimeWorker`, `CliRuntimeClient` and `OrbitStore`; verified `orbit --help`, `orbit --version` and command surface without launching the native GUI.
- Verification: 169 consolidated pinned offline tests, 23 Skills/MCP fixtures, `agent_ui` check, scoped Clippy `-D warnings` and fmt passed. Live MCP transport, full CLI approval/streaming, native diff/diagnostics and release build remain deferred.

## 2026-12-13 — RECOVERY + COMMAND + NATIVE REVIEW

- Added process-backed runtime ownership recovery using a Windows named mutex and monotonic SQLite generation validation; unexpected fixture process exit reacquires safely while stale generations are rejected.
- Replaced bounded checkpoint references with versioned typed checkpoint payload persistence/restoration and fail-closed identity/action validation.
- Added explicit `ExecuteUserCommand` over the existing bounded typed process runner. Autonomous Agent command execution remains unavailable without OS-backed containment.
- Connected durable Orbit changes to the existing native GPUI Manage surface as a changed-files/disposition view; verified unified diff and review action wiring remain deferred.
- Verification: 145 pinned offline Orbit tests PASS, native bridge 1/1 PASS, Clippy/fmt/check PASS; no executable launch or release build.

## 2026-12-13 — STORE-002-FIX + REVIEW-002

- Moved durable request/network/reservation authorization into the gateway dispatch boundary before provider transport, with an explicit dispatch-boundary record and fail-closed authorizer errors.
- Added deterministic zero-transport regression for failed durable authorization and provider observation of the committed boundary.
- Persisted review attribution/dispositions through the existing change ledger and verified close/reopen restoration; native review diff UI remains deferred because no production Orbit diff surface is connected.
- Final consolidated verification: 142 tests PASS; stale-owner recovery, full typed checkpoint restoration and the existing GPUI test hang remain open.

## 2026-12-13 — STORE-002

- Added additive `orbit_store` schema v2 for logical requests, network attempts, lifecycle/usage, checkpoints, changes, recovery and single-writer ownership.
- Connected runtime dispatch, stream lifecycle, usage/quota accounting, checkpoints, native change records and review dispositions to durable storage; restored request/review records on restart.
- Added real temporary-database tests for reopen/idempotent usage, redaction, rollback, corruption fail-closed and ownership release/reacquire; provider-fixture request lifecycle survives restart.
- Verification is 141 Orbit tests PASS. Strict crash-atomic pre-network request commit, stale-owner process recovery and full `agent_ui` hang remain debt; no executable launch.

## 2026-12-13 — EDITOR-BRIDGE-001-FIX

- Fixed nested native-workspace asset discovery without changing release embedding paths.
- Fixed bridge channel lifetime so runtime worker shutdown does not cross-thread wake GPUI's test scheduler.
- Verified the real GPUI buffer path for read, edit/save, stale conflict, patch/save and create; 137 Orbit regression tests, Clippy, fmt and `orbit` check passed.
- Full `agent_ui --lib` remains open because an unrelated context-completion test hung; no executable was launched.

## 2026-12-13 — EDITOR-BRIDGE-001

- Added the production Agent runtime-to-GPUI native buffer coordinator channel and registered it from the existing `AgentPanel`.
- Reused Zed `Project`/`Worktree`/`Buffer` APIs for native read, metadata, create, edit/patch and save operations with dirty, external-change and revision-conflict rejection.
- Verified 138 pinned offline Orbit tests, coordinator protocol 1/1, fmt, Clippy `-D warnings` and `cargo check --bin orbit`; full GPUI asset-dependent integration remains blocked and no executable was launched.

## 2026-12-13 — CORE-CLOSURE-001

- Added restart-safe journal restoration and a synthetic process-interruption fixture that preserves unresolved side effects without replay.
- Added task-turn-bound review evidence and fail-closed undo conflict handling; runtime file mutation now requires a registered native Zed buffer coordinator.
- Kept Agent command execution disabled without an OS-backed sandbox; no release build or executable launch was claimed.
- Verified 137 pinned offline Orbit tests, agent_ui test discovery/focused management test, fmt, Clippy and `orbit` binary check; Cargo.lock remained unchanged.

## 2026-12-12 — MONOLITH-NATIVE-002 Native Intelligence & Management Workspace

- Added one native GPUI management surface inside the existing AgentPanel with Model Intelligence, Observatory, Tasks, Providers and Skills / MCP navigation.
- Connected typed adapters for `ModelRegistry`, `RoutingDecision`, `ObservatorySnapshot`, `RequestLifecycle`, `QueueReadModel`, `ProviderId` and `PermissionAudit`; unavailable runtime owners remain visibly unavailable.
- Provider management is restricted to the six approved `ProviderId` values, preserves local-first/Zero-cost Lock policy and never exposes credentials or performs network requests.
- Added five focused read-model/lifecycle tests. Check, fmt, Clippy and `zed --bin orbit` verification passed; release and runtime launch remain deferred.

## 2026-12-12 — MONOLITH-NATIVE-001 Native Agentic Workspace

- Reused the pinned native Zed/GPUI `AgentPanel` and added Orbit workspace mode controls for `Ask`, `Agent`, `Plan` and `Queue`.
- Added a typed Orbit read-model boundary for local-first policy, task queue, request lifecycle and recovery state; unavailable runtime stores are labeled instead of simulated.
- Added only internal Orbit crate edges to `agent_ui`; no provider request, hosted AI connection, duplicate editor, prototype renderer, release build or executable launch.
- Pinned offline `agent_ui` check/Clippy and `zed --bin orbit` check passed; existing 109-test evidence remains reused. Native runtime and event-bridge debt remain open.

## 2026-12-12 — CORE-002-NATIVE product-first directive

- Chuyển ưu tiên sang native IDE product implementation; dừng resource optimization trên Windows và giữ nguyên mọi cấu hình hệ điều hành.
- Production release compilation chuyển `DEFERRED_MILESTONE`; development verification dùng targeted check, test, fmt và Clippy, bảo toàn verification debt hiện hữu.

## 2026-12-12 — CORE-002-NATIVE implementation

- Adapted native system window tab grouping to the Orbit identity via `paths::APP_NAME_LOWERCASE`, eliminating the remaining Zed tab-group identifier in the Orbit startup path.
- Reused pinned Zed/GPUI editor, workspace, project, terminal, Git, LSP, settings and command-palette capabilities; no duplicate editor implementation or prototype port was added.
- Fmt, `zed --bin orbit` check and Clippy passed. Existing 109 tests were not rerun because unchanged; native release and runtime launch remain deferred.

## 2026-12-12 — M0-HOME-003-SAFETY-CLOSURE

- Đóng các entry point startup cho subprocess nền, extension auto-install/update, automatic LSP, MCP, agent registry refresh và Git remote; giữ explicit terminal/local LSP là đường dẫn riêng và không tuyên bố OS sandbox.
- Probe tổng hợp PASS cho Git local, junction/reparse và namespace mutex/named pipe; symlink directory BLOCKED vì thiếu Administrator privilege. Không truy cập credential hoặc remote thật.
- 109 regression tests PASS; fmt và targeted Clippy PASS. Resource audit ghi nhận 4.41 GiB RAM trống, commit 25.99/29.79 GiB và C: còn 6.56 GiB, vì vậy chưa chạy release/launch.
- Đề xuất Owner duyệt lại upstream release profile với `-j 1`; không thay đổi profile/flags trong task này.

## 2026-12-12 — M0-HOME-003-RESOURCE-FIX

- Tách profile Windows theo kênh, dùng khóa profile cho IPC và keychain. Chặn tự khôi phục, nạp extension và LSP tự động, kết nối cloud và một số đường chạy tiến trình, tải gói và upload. Giữ quyền mạng tắt.
- Sửa đích copy ConPTY theo layout Cargo thực tế, xác nhận hai tệp trong target/debug. Thêm test profile, policy và HTTP.
- 109 test PASS, fmt và check hai binary PASS. Chưa chạy release do thiếu commit khả dụng và còn nợ kiểm chứng startup. Không chạy ứng dụng, không đổi pagefile hay profile build.

## 2026-12-12 — M0-HOME-003 Orbit Identity & Startup Safety

- Implemented Orbit identity and isolation boundaries while retaining the upstream `zed` package: `orbit.exe`, Orbit release IDs, Orbit URL/IPC and credential namespaces, validated custom data roots, and Zed-profile collision rejection.
- Disabled unsafe startup defaults and gated startup HTTP, extension auto-download/update, dev-container initialization, account authentication, web search, auto-update and telemetry upload paths.
- Fixed the official ConPTY extraction path for this host's Windows PowerShell by using `tar` on the downloaded Microsoft package; debug target copy verified.
- Pinned checks/fmt/clippy and safety tests passed; the existing 99 domain tests passed unchanged. Native release build failed at LLVM due to memory exhaustion with upstream `lto=thin`, `codegen-units=1`, `-j 1`; no executable launch occurred.

## 2026-12-12 — M0-HOME-002 Native Baseline Build

- Gate 1 native readiness PASS sau khi owner cài đúng Spectre component; strict `msvc_spectre_libs` 0.1.3 fixture và C++ `/Qspectre /MT` link đều PASS.
- Build exact pinned Windows command PASS, exit code `0`, `159m 16s`, `-j 1`; không launch ứng dụng.
- Artifact `native/target/x86_64-pc-windows-msvc/release/zed.exe` có kích thước `269,972,480` bytes và SHA-256 `d715c6230f5bd51a0c5a28de31f4522ef1f6d42681b8f1cbc707e3f3a84a4cc1`.
- PE metadata PASS: x64, Windows GUI, entry point `mainCRTStartup`; Cargo.lock hash không đổi.
- Build có warning non-fatal về thiếu `conpty.dll`/`OpenConsole.exe` trong output; chuyển xác minh packaging và first launch sang M0-HOME-003.

## 2026-12-12 — M0-HOME-001-SPECTRE-FIX

- Điều tra xác nhận DevCmd/MSVC/SDK/CMake/Ninja discovery đúng; không phải lỗi PATH hay toolset mismatch.
- Generic Spectre component được `vswhere` nhận nhưng payload `lib\spectre\x64` thiếu; dependency `msvc_spectre_libs` 0.1.3 strict fixture tái hiện lỗi.
- Xác định component version-specific cần cài: `Microsoft.VisualStudio.Component.VC.14.44.17.14.x86.x64.Spectre`.
- Setup modify không elevated trả exit 1; không copy library, không patch safety check, không disable Spectre và chưa build native app.

## 2026-12-12 — M0-HOME-001-FINAL

- Owner-installed VS components verified: CMake/Ninja and standard MSVC/SDK tools work in x64 Developer Command Prompt.
- CMake/Ninja C++ configure/build fixture passed on D:.
- Spectre component is reported by `vswhere`, but the expected `lib\spectre\x64` directory is absent; strict `msvc_spectre_libs` fixture failed, so native readiness remains blocked.
- Source reconciliation and Cargo.lock integrity remain PASS; no full native application build or launch was performed.
- Proposed M0-HOME-002 baseline is pinned Rust MSVC, package `zed`, release profile, x64 target, `--locked`, initial `-j 1`.

## 2026-12-12 — HOME-MODE-001

- Kích hoạt HOME_MODE theo xác nhận của Product Owner; source reconciliation và handoff hashes khớp, không reset/checkout/commit/push.
- Bổ sung pinned Rust 1.100.0 MSVC components/targets; không đổi global default.
- Sửa lỗi format và ba lỗi scoped được MSVC check/clippy phát hiện trong context/gateway tests.
- MSVC metadata, check, test, fmt check và clippy cho bốn Orbit crates đều PASS; 99 tests pass, 0 fail/ignored; doc-tests 0.
- C/C++/SDK/resource/Rust probes PASS; CMake và Spectre libraries vẫn thiếu do VS Installer cần quyền elevated.
- Full native application build/launch và runtime/provider verification tiếp tục DEFERRED cho task kế tiếp sau khi hoàn tất prerequisite.

## 2026-12-11 — UI-007

- Đưa continuous conversation thành interaction chính của Agent; thêm mode Ask/Agent/Plan/Queue, session history/resume/stop/retry, mentions/attachments và expandable synthetic tool activity.
- Thêm changed-files review card với diff, origin Agent/user, Review Changes, scoped Undo, local Git/history và remote state rõ ràng; không mô phỏng commit/push thành công.
- Bổ sung thiết kế IDE/standalone CLI dùng chung Agent Runtime và proposed CLI commands; Node syntax check đạt, browser verification `DEFERRED_HOME`.

## 2026-12-11 — UI-006

- Tinh chỉnh Agent right sidebar: primary `Run Prompt` luôn rõ ràng, secondary actions vào overflow, tabs/toolbar gọn hơn, timeline và checkpoint details progressive disclosure.
- Thay robot SVG đơn giản bằng asset mascot local owner-provided, mapping 8 state, fallback tĩnh, status text riêng và reduced-motion/visibility safety.
- Node syntax check 9 JS files đạt; browser verification và animation/a11y behavior chuyển `DEFERRED_HOME`.

## 2026-12-11 — HOME-HANDOFF-001

- Ghi inventory filesystem, bốn Orbit crates, modules/tests, SHA-256 hiện tại của Cargo.lock và source/test manifest.
- Ghi rõ generated/local material, credential boundary, provenance limitation, missing/unexpected classification và HOME_MODE execution order; không transfer hoặc synchronize dữ liệu.
- Handoff chỉ sẵn sàng cho owner reconciliation; compile/test/runtime vẫn `DEFERRED_HOME`.

## 2026-12-11 — NATIVE-UI-MAPPING-001

- Bổ sung mapping native GPUI cho 9 route, Command Palette/Notification Center, 4 workspace mode, token/motion/a11y/localization và read-model/event bridge.
- Xác định reuse/adaptation/new ownership bằng symbol cục bộ; bảo toàn editor, terminal, project, Git và LSP; định nghĩa thứ tự CORE-002 sau startup-safety gates.
- Chỉ static design review; native compilation, runtime và acceptance verification vẫn `DEFERRED_HOME`.

## 2026-12-11 — AGENT-INTEGRATION-DESIGN-001

- Mở rộng `AGENT_RUNTIME_SPEC.md` thành lifecycle thiết kế đầy đủ từ task start đến stream/tool completion, recovery và restart.
- Ghi rõ ownership của mọi identity, thứ tự context/routing/quota/dispatch, transaction boundaries, GPUI/worker responsibilities và minimal integration interfaces.
- Định nghĩa 10 HOME_MODE acceptance scenarios và ghi nhận các API/integration blocker; không sửa production source.

## 2026-12-11 — DOMAIN-REVIEW-001-FIX

- Sửa context optimizer để mandatory items không bị category quota làm lỗi sai; giữ global checked budget và đồng bộ usage/savings.
- Sửa gateway ordering và safety: tracking/reservation trước provider start, cleanup cho rejection, preserve `OutcomeUnknown` cho transport uncertainty, duplicate/capacity guards.
- Thêm regression tests cho mandatory quota, global overflow, provider failure/uncertainty, duplicate dispatch và capacity exhaustion; Cargo/Rust vẫn `DEFERRED_HOME`.

## 2026-12-11 — DOMAIN-REVIEW-001

- Hoàn tất targeted static integration review cho `orbit_core`, `orbit_models`, `orbit_tasks` và các module liên quan của `orbit_agent`; không sửa production source.
- Ghi nhận confirmed High defect trong context mandatory/category quota, cùng các integration/memory/dispatch risks cần xử lý trước HOME_MODE.
- Hợp nhất review findings, baseline 71 tests và danh sách test mới vào verification trackers; Cargo/Rust vẫn `DEFERRED_HOME`.

## 2026-12-11 — STORE-DESIGN-001

- Bổ sung durable persistence/crash-recovery architecture vào `PERSISTENCE_SECURITY.md`.
- Ghi nhận ownership/schema/identity/versioning, transaction intent ordering, fail-closed recovery, unresolved reservation handling, approval invalidation, bounded retention và credential minimization.
- Đánh giá local `db`/`sqlez` evidence ở connection/savepoint/migration/write-queue level; chưa implement `orbit_store` hoặc storage tests.

## 2026-12-11 — TOOL-DOMAIN-001

- Thêm pure Tool Permission Engine trong `orbit_agent`, tái sử dụng `ActionId`, `TaskId`, `ExecutionAttemptId`, `ToolEffect`, `LocalFirstPolicy` và journal outcome semantics.
- Thêm scoped permissions, explicit single-use approvals, dispatch-time revalidation, policy/cancellation/unresolved-outcome precedence và bounded minimal audit metadata.
- Không thêm execution/transport/filesystem/sandbox; regression tests đã chuẩn bị nhưng Cargo compilation/test execution là `DEFERRED_HOME`.

## 2026-12-11 — TOKEN-DOMAIN-001

- Mở rộng Context Engine hiện hữu với deterministic token optimization theo category và model budget.
- Thêm revision-aware session ledger/history bounded, incremental recording, reuse gate theo receiving session và failover budget recalculation.
- Giữ mandatory context, unresolved tool outcomes, trust/provenance; thêm estimated savings tách khỏi provider-reported usage.
- Đã chuẩn bị regression tests; chưa chạy Cargo/test/compile do OFFICE_MODE, không sửa Cargo.lock và không có provider/cache/tokenizer/scanner implementation.

## 2026-12-10 — TOKEN_EFFICIENT_DEVELOPMENT

- Chuẩn hóa `STATUS.md` làm current state và `CHANGELOG.md` làm nhật ký tóm tắt.
- Giới hạn report riêng cho milestone lớn, critical failure, security audit hoặc yêu cầu của Product Owner.
- Bổ sung quy tắc targeted inspection, không đọc/dump tài liệu và log lớn khi không cần.
- Giữ nguyên verification quality, test coverage, lịch sử và liên kết hiện có.
- Không tạo task spec/plan riêng cho task đơn giản.

## 2026-12-10 — UI session, notification và timeline fix

- Thêm close button cho từng Agent Session tab, đóng tab active sẽ chuyển sang session kế/ trước.
- Tách Planning/state + tốc độ/tokens thành hàng metadata; title dài tự reflow ở hàng riêng.
- Giới hạn notification layer theo viewport, có vùng cuộn nội bộ và không che status bar.
- Playwright MCP và `node --check` đã pass; không sửa native source hoặc Cargo.lock.

## Archive mapping — applied 2026-12-10

- `docs/archive/reports/`: 22 historical reports; giữ nguyên tên và nội dung.
- `docs/archive/tasks/`: 20 completed/historical task specs; giữ nguyên tên và nội dung.
- `docs/archive/plans/`: 1 completed execution plan; giữ nguyên tên và nội dung.
- `docs/reports/M0-HOME-001.md` và `docs/tasks/M0-HOME-001.md`: giữ active vì còn blocker.
- `docs/STATUS.md`: không archive; chỉ chứa current state và blocker đang hoạt động.

## 2026-12-10 — DOCS-CLEANUP-001

- Consolidated historical documents into archive directories without deletion or overwrite.
- Updated moved-file references and preserved active architecture/design/current blocker documents.
- Duplicate/obsolete candidates remain proposals only; no document was deleted.

## Duplicate/obsolete candidates — proposal only

- `docs/archive/reports/AI-DOMAIN-001.md`: partially superseded by AI-RESEARCH-001 correction; retain as historical evidence.
- `docs/archive/tasks/CORE-001.md`, `AI-DOMAIN-001.md`, `AI-RESEARCH-001.md`: implementation history partially superseded by REBUILD task lineage.
- `docs/archive/plans/2026-12-09-ai-research-001.md`: execution detail overlaps with the AI-RESEARCH-001 report.
- `docs/archive/reports/UI-005.md` and `UI-005-FIX.md`: review for future consolidation only; preserve until UI verification debt closes.

## 2026-12-10 — M0-HOME-001-FIX OFFICE audit

- Source inventory and Cargo.lock hash verified; no production source or Cargo.lock changed.
- Native prerequisite installation and MSVC verification deferred because this is OFFICE_MODE.
- A rustup query unexpectedly started MSVC toolchain synchronization; it was interrupted, leaving a partial toolchain without manifest.
- No cleanup or reinstall was attempted; HOME_MODE must repair it using the pinned toolchain and official prerequisites.

## 2026-12-10 — UI-005-QA browser verification

- Playwright MCP verified 9 navigation routes plus Notification Center, required interaction groups, three viewports, accessibility, EN/VI, reduced motion and console output.
- Local prototype server was bound to `127.0.0.1` and stopped after the run; no prototype/native source was changed.
- Result is `PARTIAL`: Agent prompt draft does not survive reload (Medium); no Critical/High defects observed.

## 2026-12-10 — UI-005-QA-FIX Offline First

- Khôi phục `layout.agentPromptDraft` từ LocalStorage và khởi tạo mặc định là chuỗi rỗng.
- Giữ nguyên multiline/Vietnamese, explicit clear và wrapper xóa draft sau submit thành công.
- Node VM regression kiểm tra round-trip, invalid storage, storage unavailable và state retention; `node --check` pass.
- Browser verification `DEFERRED_HOME` vì chưa có Owner confirmation cho localhost/Playwright; màn hình thứ 10 là Command Palette overlay.

## 2026-12-10 — UI viewport clipping fix

- Thêm `100dvh` fallback và giới hạn chiều cao Bottom Panel theo viewport khả dụng.
- Giữ header Terminal/Problems/Git và shell/gateway tabs không bị co; nội dung panel cuộn nội bộ.
- Static regression và `node --check` pass; browser verification vẫn `DEFERRED_HOME`.

## 2026-12-10 - NATIVE-SAFETY-AUDIT-001

- Audited the pinned Zed v1.31.0 native startup path and identified actual initialization/network boundaries.
- Confirmed local DB, session, editor/project/terminal/Git/LSP paths and identified Zed identity/IPC/data isolation gaps.
- Recorded automatic outbound risks for telemetry, crash handling, auto-update and extension maintenance; hosted AI/cloud/remote remain policy-gated.
- Updated STATUS coverage wording; no native source, Cargo.lock, build or runtime was changed.

## 2026-12-10 - NATIVE-SAFETY-DESIGN-001

- Added file/symbol-level design for Orbit identity, paths, credentials, IPC and first-launch local-first enforcement.
- Reused `orbit_core::LocalFirstPolicy` as the canonical policy; identified shared HTTP and background-task bypass points.
- Corrected STATUS: 9 routes; Command Palette and Notification Center are overlays; draft persistence implementation is fixed and browser reload remains deferred.

## 2026-12-10 - NATIVE-SAFETY-DESIGN-001-FIX

- Preserved internal Cargo package `zed`; narrowed Orbit identity changes to executable, bundle, profile, credential and IPC namespaces.
- Added v1 capability disablement, scoped non-reusable authorization, policy/cost allowlists and defense-in-depth network boundary requirements.
- Added Windows reparse-point/path collision requirements and synthetic/mock HOME_MODE tests; baseline build remains a prerequisite.

## 2026-12-10 - OFFICE-SESSION-CLOSE

- Marked `NATIVE-SAFETY-DESIGN-001-FIX` as `DESIGN_APPROVED` and its FIX section authoritative over earlier conflicting design statements.
- Preserved browser, MSVC, compilation and runtime verification debt; next execution mode is `WAITING_FOR_HOME_MODE`.

## 2026-12-10 - GATEWAY-DOMAIN-001

- Added transport-independent `orbit_agent` gateway contracts using existing routing, scheduler, recovery, usage and performance APIs.
- Added opaque provider requests, six-provider allowlist, lifecycle/stream events, logical and network attempt identity, stale-event rejection and cancellation.
- Added dispatch revalidation, reservation release and unknown-outcome reconciliation without HTTP, credentials or new dependencies.
- Added synthetic mock-provider regression tests; Cargo/Rust execution remains `DEFERRED_HOME` and Cargo.lock was not changed.

## 2026-12-10 - CONTEXT-DOMAIN-001

- Added deterministic typed context selection and budget enforcement in `orbit_agent` using existing checkpoint/recovery handoff types.
- Added required/optional ordering, provenance and revision-aware deduplication, verified/estimated token accounting and checked budget arithmetic.
- Added bounded payload validation, typed insufficient-budget errors, mandatory unresolved-outcome handling and untrusted file/tool classification.
- Added synthetic regression tests for boundaries, overflow, ordering, deduplication, trust and smaller replacement-model handoff reconstruction.
- Static verification only; Cargo/Rust execution remains `DEFERRED_HOME`, with no dependency or Cargo.lock changes.

## Documentation classification

- Active: root control docs plus `M0-HOME-001` task/report and current blocker references.
- Reference: `docs/architecture/` and `docs/design/` specifications, including approved design evidence.
- Historical: `docs/archive/reports/`, `docs/archive/tasks/`, and `docs/archive/plans/`.
- Physical duplicates/obsolete files were not removed; four consolidation candidates remain proposals above.
- UI-007 offline verification: 11 JavaScript syntax checks and 5 regression checks passed; browser verification remains DEFERRED_HOME.
- UI-008: mở rộng review UI-007 thành workspace diff riêng, hỗ trợ file status, navigation, unified/side-by-side, origin/conflict blocking, execution log, Git state separation và synthetic stage/commit confirmation.
- UI-009: bổ sung thiết kế standalone CLI dùng chung Agent Runtime và interactive synthetic CLI preview trong Agent workspace; hỗ trợ slash commands, streaming/tool summary, approval-safe headless behavior, cancellation và plain-text/JSON boundary.
- Offline verification UI-009: 12 JS syntax checks passed; existing UI-007/UI-008 regression passed 10 checks; targeted CLI preview regression passed 6 checks.
- UI-010: thêm Context Inspector progressive disclosure, token/category accounting, attachment revision/pin/remove, permission decision/approval controls, cancellation/reconciliation states và model/quota context warnings bằng synthetic read models.
- Offline verification UI-010: 13 JS syntax checks passed; UI-007/UI-008 passed 10 checks, UI-009 passed 6 checks and UI-010 passed 13 checks.
- UI-010-HOTFIX: sửa root cause composer clipping bằng flex containment và single conversation scroll owner; loại floating Notification/DND controls khỏi Agent workspace, thêm compact bell và Settings > Notifications.
- UI-010-HOTFIX verification: 14 JS syntax checks passed; existing UI-007/UI-008, UI-009 and UI-010 regressions passed (10 + 6 + 13 + 7 checks).
- UI-011: áp dụng visual layer Monolith v2.0 Agentic Minimalism cho canvas/shell/editor/Agent/review/CLI/model/ops/settings; giữ nguyên state/actions, Orb, reduced motion và hotfix composer/notification. Trạng thái `DRAFT_PENDING_VISUAL_APPROVAL`.
- UI-011 offline verification: 15 JS syntax checks passed; UI-007/UI-008 10, UI-009 6, UI-010 context 13, hotfix 7 and UI-011 visual-system 12 checks passed. No v2 Design Freeze declared.
- UI-011 structural refinement: giảm duplicated controls/nested containers, đưa Plan/tool activity/context chips vào conversation hierarchy và cập nhật native mapping + HOME-HANDOFF inventory hashes; chưa visual approve/freeze.
- Final UI-011 static run after structural refinement: 15 syntax checks passed; preserved 36 UI-007–UI-010 checks and added 12 visual-system checks, all passed.
- UI-011-FIX: tinh chỉnh Agentic UX theo Kern hierarchy, giảm clutter, chuyển mode/model vào composer, thêm Agents header/history, inline plan/tool activity, compact send/stop, context removal và Orb vào Agent area.
- Verification: 9 prototype JS syntax checks và 60 regression checks PASS; visual approval/Design Freeze chưa được declare.
- Owner đã cấp phép local UI testing; Playwright MCP xác minh Live Server hiện hữu tại `127.0.0.1:5500/prototype/` ở 1280x720, 1440x900 và 1920x1080. Sửa inline Orb positioning để mascot nằm trong Agent panel; kiểm tra composer/status ownership, notification placement, reduced motion và console mới (0 error). Dải 390px được ghi nhận là desktop shell ngoài viewport, cần browser review riêng.
- UI-011-FIX-02: sửa collision Orb bằng dedicated 42px flex row ngay trên composer; loại fixed/absolute positioning và inline offset. Playwright xác nhận không giao cắt với header/tabs/History/close/conversation/composer/status ở ba viewport; 9 syntax, 60 regression và 8 Orb checks PASS.
- UI-011-FIX-03: sửa workspace splitters bằng pointer capture, pointerup/pointercancel/lost-pointer cleanup, direct sizing during drag, viewport-aware clamps, keyboard arrows, double-click reset và per-project/workspace-mode persistence hiện hữu. Actual Playwright mouse checks tại 1280×720, 1440×900, 1920×1080: splitter dimensions thay đổi, composer/Orb vẫn visible, console 0 lỗi; 13 targeted resize checks PASS.
- UI-011-FIX-04: khắc phục composer clipping do intrinsic flex sizing và migration 360px cũ; dùng container query để chuyển mode sang dropdown ở panel hẹp, giữ model/mode/send/stop, wrap context/chang-file và bảo toàn Orb. Playwright mouse drag 260/300/360/420/500/600px và targeted adaptive checks PASS.
- IDE-CORE-001: hoàn tất static audit capability IDE theo source Zed local và prototype; ghi rõ INHERIT/ADAPT/IMPLEMENT/UNVERIFIED, keybinding VS Code và thứ tự native implementation. Không claim native runtime; HOME_MODE verification vẫn mở.
- IDE-CORE-002-PREVIEW: thêm synthetic Explorer actions/CRUD/context menu, editable buffer, dirty/save/save-all/undo/redo, Quick Open `Ctrl+P`, command registry và Add to Agent Context; Playwright + targeted regression PASS, native integration vẫn DEFERRED_HOME.
## 2026-12-11 - IDE-CORE-003-PREVIEW

- Added a synthetic professional editor presentation over existing prototype state: bounded escaped syntax tokens, multi-language fixtures, dynamic gutter, active line, diagnostics/Git markers, breadcrumbs, bracket/color decoration, fold controls and status metadata.
- Preserved editable buffers and avoided full shell rerender on caret/type updates; cursor/selection/scroll state and editor settings persist per synthetic file/session.
- Added native Zed evidence/classification for language highlighting, semantic tokens, gutter, folding, diagnostics, document colors, Git/blame, symbols/inlays and settings; no native capability claim.
- Verification: all prototype syntax checks, 117 existing regression checks and 34 new IDE-CORE-003 checks pass. Authorized Live Server/Playwright checks pass for edit history, fixtures, settings reload and three viewport sizes; HOME_MODE debt remains open.
- 2026-12-11 — IDE-CORE-003-PREVIEW-FIX-01: sửa editor projection dùng range folding chính xác thay heuristic 4 dòng; giữ source buffer qua visible-line map, đồng bộ gutter/code, caret an toàn, SVG chevron và tắt spellcheck/autocorrect/autocapitalize. Browser/Node evidence ghi nhận trong STATUS; native verification vẫn DEFERRED_HOME.
## 2026-12-13 — AGENT-RUNTIME-001

- Thêm shared `orbit_agent` runtime làm authority cho session/turn, mode, context, task queue, routing, gateway stream, permission và bounded event bridge.
- Nối `AgentPanel`/management surface vào runtime read model thật; giữ synthetic provider/executor và in-memory boundary để không phát sinh side effect.
- Đã xác minh 111 test domain, fmt, Clippy targeted và `zed --bin orbit` check; chưa release build/launch.

## 2026-12-13 — AGENT-RUNTIME-002

- Thêm `AgentRuntimeWorker` nền với bounded command/event queues, typed tickets, backpressure, stream coalescing, critical-event preservation và graceful shutdown.
- Thêm `GpuiRuntimeClient`/`CliRuntimeClient` dùng chung runtime contract; `AgentPanel` chuyển sang worker ownership.
- Xác minh 118 domain tests, focused management 5/5, fmt, Clippy và `zed --bin orbit`; giữ provider/executor production fail-closed.
- Phân loại mẫu `agent_ui` failure: thiếu `settings/default.json` tại util fixture; không sửa upstream suite.

## 2026-12-13 — GATEWAY-001

- Thêm adapter P0 Groq và OpenRouter, dùng transport `http_client`/SSE `open_ai` sẵn có, không mở khóa `BlockedHttpClient` toàn cục và không thêm provider ngoài phạm vi.
- Nối background provider stream vào event channel của `AgentRuntimeWorker`; giữ request/attempt identity, Zero Cost Lock, cancellation, bounded buffers, timeout/redirect/destination policy và credential redaction.
- 125 test Orbit, 7 provider fixture, fmt, Clippy `orbit_agent` và `zed --bin orbit` check PASS. Không chạy release build, executable launch hoặc live provider request.
- Live inference được ghi nhận `LIVE_INFERENCE_NOT_RUN`; STORE-001 chỉ bắt đầu sau khi GATEWAY-001 được owner chấp nhận.

## 2026-12-13 — STORE-001

- Thêm `orbit_store` durable local store trên `sqlez` với schema versioning, WAL/integrity check, transaction savepoint và typed session/turn/task/journal/quota records.
- Nối persistence tùy chọn vào `AgentSessionDriver`/`AgentRuntimeWorker`; lưu intent trước task dispatch, stream response/lifecycle sau event, redaction credential-like tokens và fail-closed khi DB/path hỏng.
- Verification: 92 targeted tests, fmt, Clippy targeted và `zed --bin orbit` check PASS; không chạy release build hoặc executable launch. Recovery/cross-process/crash harness còn là debt có ghi rõ trong STATUS.

## 2026-12-13 — TOOL-RUNTIME-001

- Thêm typed coding-tool registry với workspace containment, bounded file operations, revision conflict, protected-path và symlink/reparse fail-closed checks.
- Thêm explicit command/Git boundary với executable/cwd/env allowlist, output/timeout/cancellation và không shell/package-manager/elevation/network-shaped execution; mutation intent được ghi qua durable journal trước side effect.
- Thêm review ledger và undo an toàn cho file agent-created khi revision còn khớp; không thực hiện Git reset/clean.
- Verification: 97 targeted Orbit tests, fmt, Clippy targeted và `zed --bin orbit` check PASS. Dirty buffer/LSP/diagnostics/UI review, cross-process và OS-level sandbox vẫn là verification debt; không release build hoặc launch.

## 2026-12-13 — REVIEW-001

- Bổ sung review disposition typed (`Pending`, `Accepted`, `Rejected`, `Conflict`) và nguồn thay đổi `Agent/User/External/Unknown` trong change ledger.
- Accept chỉ cập nhật review state; reject dùng undo revision-aware qua cùng permission/durable-intent boundary, không Git reset/clean/remote.
- Verification: 97 Orbit tests, fmt, Clippy targeted và `zed --bin orbit` check PASS; native buffer/diff hunk UI, durable review restore và các loại undo ngoài file mới vẫn mở.

## 2026-12-13 — ORBIT-MASTER-REVIEW-001

- Review/fix implementation: khóa Agent command tool khi chưa có OS-backed sandbox; bổ sung từ chối ADS/device-name Windows và phân loại boundary violations thành `Denied`.
- Mutation runtime fail-closed khi thiếu durable store, lỗi review persistence hoặc lỗi ghi outcome sau side effect; trả `OutcomeUnknown` và giữ action unresolved.
- Change attribution dùng task-turn binding thay vì turn mới nhất; regression bao phủ hai turn trong cùng session.
- Verification: consolidated Orbit scope **135 passed, 0 failed, 0 ignored**; fmt, Clippy 5 crates, `zed --bin orbit` check và `git diff --check` PASS. Không release build, launch, live inference, commit/push hoặc sửa Windows.
- Milestones SKILLS/MCP, full CLI shared-runtime, native review UI, E2E process recovery, QA, release và final handoff chưa được đánh dấu hoàn thành.

# ORBIT-PRE-RELEASE-002 - 2026-12-16

- Connected native `InspectDiagnostics` requests to the existing Zed/GPUI diagnostics collector through `NativeBufferCoordinator`; no parallel diagnostics engine or fabricated result was added.
- Added non-blocking `drain_events` to the shared GPUI/CLI runtime clients. Standalone CLI prompt commands now consume the worker event buffer and expose observed session/turn events.
- Verification: `orbit_agent` **60/60**, offline locked check for `orbit_agent`/`orbit_cli`/`agent_ui`, fmt, Clippy `-D warnings`, isolated CLI help/status/ask, and diff check PASS. Cargo.lock unchanged. Native diff/review, live provider/MCP and full CLI matrix remain open.

# ORBIT-PRE-RELEASE-003 - 2026-12-16

# ORBIT-CORE-ACCEPTANCE-001 - 2026-12-16

# NATIVE-REVIEW-CLOSURE-001 - 2026-12-16

## 2026-12-17 - NATIVE-REVIEW-CLOSURE-001 RESUME

- Added a disposable test-only Agent mutation fixture using the actual runtime worker, typed tool boundary, native project buffers and durable review records; it covers create, multiple-file edits, separated hunks, Accept, Reject, duplicate review protection and restart restoration.
- Added deterministic debug selectors to Orbit review buttons for GPUI inspection. The fixture verified the production review entity path, but `simulate_click` did not reach Button handlers; click-level native acceptance remains explicitly open.
- Verification: fixture `1/1`, consolidated Orbit regression `169/169`, offline locked check, fmt, Clippy `-D warnings`, diff-check PASS. No new dependency; Cargo.lock unchanged.

- Connected Orbit `ChangeRecord` review to the existing Zed `BufferDiff`/`MultiBuffer`/`SplittableEditor` path with read-only original evidence and current native project buffers.
- Added native review controls for open file, previous/next hunk, Accept, Reject and Undo, with explicit unavailable evidence and conflict/outcome states. Reject/Undo continue through runtime revision, permission and durable-intent boundaries.
- Native AgentPanel now uses the profile-scoped Orbit store. Verification: 169/169 consolidated Orbit tests, 5/5 focused management tests, check/fmt/Clippy/diff-check, debug build and disposable startup/close PASS.
- Classification remains `NATIVE_REVIEW_PARTIAL`: no real Agent mutation fixture was available for production UI click/restart acceptance.

- Added a typed native diagnostics payload (`path`, range, severity, message and source) behind `InspectDiagnostics`, reusing the existing Zed/GPUI project buffer diagnostics service; no second diagnostics engine or LSP download path was added.
- Verification: `orbit_agent` targeted suite 125/125, focused `agent_ui::orbit_management` 5/5, offline locked check, fmt, Clippy `-D warnings` and diff-check PASS.
- Core acceptance remains `CORE_WORKFLOW_PARTIAL`: Orbit-native diff/review hunk UI and action bridge, full lifecycle E2E and complete CLI command/recovery acceptance remain open.

- Added a single event-driven GPUI runtime subscription in `AgentPanel` using the existing bounded worker event buffer; refreshes shared management state and exits safely when the panel is gone.
- Corrected Windows PE product-facing metadata from Zed to Orbit while retaining upstream copyright/provenance. Added an explicit disposable-profile guard for verification harnesses; normal user default profile behavior remains unchanged.
- Final development artifact built and launched only as Orbit with a disposable profile. Metadata/hash, startup namespace, responsive window and graceful close verified.
- Verification: consolidated offline locked regression 169/169, focused management 5/5, fmt/check/Clippy/diff PASS. CLI latency measured from the correct CLI artifact: help 55.42 ms, status 184.29 ms, ask 125.81 ms. No release/package/signing action.

## 2026-12-18 — NATIVE-REVIEW-CLOSURE-001 FINAL ACCEPTANCE

- Confirmed GPUI click-dispatch root cause: the test path needed mouse-move before mouse-up/click for Button hitbox capture; production review Button handlers were not replaced or bypassed.
- Updated `orbit_agent::undo_change` to persist successful Undo as `Rejected`; the existing deterministic fixture now verifies event-driven Open/Prev/Next/Undo/Reject-conflict/Accept, duplicate protection, disk preservation and restart state.
- T08 and T15 pass in the scoped fixture. T09 remains open because the production dirty-buffer guard is source/backend verified, but a review-pane end-to-end unsaved-buffer interaction was not safely automated. T03/T06 remain partial as documented.
- Verification: consolidated pinned offline regression `169/169`, native fixture `1/1`, affected check, fmt, Clippy `-D warnings`, diff-check and debug build PASS. Artifact hash: `14d13cc45f8e4e1c1ec586602206be4f359618ad778d85c6fa5b77be663140ba`.
- Disposable executable startup reached Restricted Mode and closed gracefully; no review records were fabricated, no release/package/signing, commit or push was performed. Classification remains `NATIVE_REVIEW_PARTIAL`.

## 2026-12-18 — NATIVE-REVIEW-CLOSURE-001 REMAINING GATES

- T09 is stopped at the approved owner-assistance gate: the production dirty-buffer guard is present, but no genuine fixture profile can be connected to the running executable without fabricating durable records or adding another harness.
- T03 management navigation and T06 clean native Reject remain unstarted by dependency. Existing startup-only disposable profile is explicitly not review evidence.
- Recorded the exact disposable launch command and owner click/restart checklist in `docs/STATUS.md`; no source, dependency, Windows configuration, release, commit or push action was added.

## 2026-12-18 — NATIVE-REVIEW-CLOSURE-001 ACCEPTANCE BLOCKER RESOLUTION

- Investigated T09 using the actual project `Buffer::edit`/`Buffer::is_dirty` path, `NativeBufferBridge`, `AgentPanel::execute_native_buffer_operation`, the existing `AgentRuntimeWorker` fixture and the production Undo Button event path.
- The minimal bridge experiment compiled but the focused GPUI test hung at `running 1 test` before any result; it was stopped at the bounded wait and reverted. This is a confirmed fixture GPUI bridge/scheduler deadlock, not evidence for T09 PASS.
- T03 and T06 remain dependency-gated on T09. Existing `169/169` regression and native fixture `1/1` evidence are reused; classification remains `NATIVE_REVIEW_PARTIAL` and no executable Review Changes evidence is claimed.

## 2026-12-19 — CONTINUOUS PRODUCT DEVELOPMENT HANDOFF — T03/T06

- Owner-approved Option B allowed T03 and T06 to proceed independently; T09 and running-executable Review remain deferred pre-release blockers.
- The existing GPUI fixture now verifies management-level changed-file navigation through the Review page and a clean native Reject through mouse-move plus click, including buffer/disk restoration, durable disposition, attribution and duplicate-action safety.
- `agent_diff::tests::test_native_review_uses_deterministic_agent_worker_fixture`: `1 passed, 0 failed` with 617 filtered. A scoped successful review outcome reloads the open project buffer; conflict/failed outcomes do not reload it. No executable, release, commit or push action was performed.

## 2026-12-19 — AGENT-CONVERSATION-STREAMING-CLOSURE-001 CHECKPOINT

- Registered the canonical task identifier because no existing repository identifier was found. Orbit runtime/backend remains reusable and shared; native AgentPanel conversation remains on the inherited ACP `ConversationView` path rather than Orbit runtime events.
- New backend evidence: runtime `17/17` and worker `8/8` PASS for sessions, modes, stream lifecycle, stale/duplicate handling, cancellation, restart and unresolved shutdown. The native persistence UI test exceeded the bounded 60-second limit and was stopped; no timeout or skip was added.
- Conversation classification is `AGENT_CONVERSATION_STREAMING_PARTIAL`; C01–C20 native acceptance is not claimed. No live provider/MCP, executable, release, commit or push action was performed.

## 2026-12-19 — FINAL VERIFICATION CHECKPOINT

- Removed two redundant selector conversions found by targeted Clippy; `fmt --check`, locked offline `cargo check` for `orbit_agent`/`agent_ui`/`zed --bin orbit`, targeted Clippy `-D warnings`, and `git diff --check` all exit 0.
- Cargo.lock remains unchanged at SHA-256 `7799d7105ae84346d94308a3a34c8c78c85af7c017f643b0dd84a3bb7a674a40`; generated Rust metadata was restored and is not included in the checkpoint.
- No new runtime, executable, provider/MCP, release, commit or push claim; T09 and the Orbit conversation UI bridge remain open debt.

## 2026-12-19 — ORBIT-FINAL-SPRINT M02 CHECKPOINT

- Added the first native Orbit conversation bridge inside `AgentPanel`, reusing `MessageEditor` and the existing runtime worker. It supports durable session list/new/select, prompt draft/send, stop request, mode-bar commands and runtime transcript/status refresh.
- Extended `AgentSessionReadModel` with durable turn prompt/response entries so restored sessions can render history without duplicating persistence.
- Verification: runtime `17/17`, worker `8/8`, focused management `5/5`, locked offline check, targeted Clippy `-D warnings`, fmt and diff-check PASS. Native executable/release/live provider/MCP acceptance was not claimed.
- M02 remains `AGENT_CONVERSATION_STREAMING_PARTIAL`; context attachment, model selection, approval/tool timeline and provider-backed native stream acceptance remain open.

## 2026-12-19 — ORBIT-FINAL-SPRINT M03 CHECKPOINT

- Reused the existing typed command/permission boundary and verified the full `orbit_agent` library at `60/60`; no unrestricted command or OS-sandbox claim was introduced.
- Built `orbit_cli` in an isolated temporary target to avoid the shared `orbit.exe` name collision. Build, CLI help, disposable status and disposable ask all exited `0`; ask emitted session/turn events.
- M03 remains partial because the complete interactive CLI lifecycle and cross-owner recovery matrix were not run. Temporary CLI target/profile were removed; native IDE artifact and normal profile were untouched.

## 2026-12-19 — ORBIT-FINAL-SPRINT M04/M05 CHECKPOINT

- Deterministic Skills/MCP suite `23/23` passed, including explicit approval, schema validation, bounded output, identity isolation, unknown-outcome protection and local-first policy rejection.
- Deterministic provider suite `7/7` passed for approved adapter fixtures, streaming/cancellation, endpoint policy, error classification and credential redaction. Live provider/MCP operations were not run.
- No external destination, credential, paid service or network side effect was used; release status remains blocked by mandatory native acceptance debt.

## 2026-12-19 — T09 DIRTY-BUFFER CLOSURE

- Added a fail-closed dirty `MultiBuffer` guard to the production Orbit review pane before Reject/Undo runtime dispatch.
- Extended the existing deterministic GPUI fixture with an actual unsaved native edit and actual Reject Button event. It verifies no durable disposition change, preserved user buffer/disk content, then clean Reject after reload. Fixture `1/1` passed.
- T09 is closed for scoped GPUI acceptance; running-executable Native Review remains mandatory pre-release debt. No bridge/scheduler workaround, bypass or fabricated record was introduced.
- Consolidated Orbit regression after the guard passed `169/169`; no Cargo.lock or dependency change.

## 2026-12-19 — ORBIT-FINAL-SPRINT NATIVE DEBUG BUILD CHECKPOINT

- Re-ran the pinned native build from `native/` so Cargo loaded `native/.cargo/config.toml`: offline/locked Rust 1.100.0 MSVC, `-j 1`, `zed --bin orbit`, exit `0` in `2m46s`.
- Confirmed the prior linker failure was invocation-context drift: root-directory execution omitted the native config and mixed Rust `/MD` with pinned WebRTC `/MT`; no source, dependency or Spectre bypass was introduced.
- Verified debug artifact `orbit.exe` (`480,234,496` bytes, SHA-256 `f64843eb0d6358b27dcb2306ce11e20cbf1e9f00b2398ec972a1665d85cf89f5`), x64 Windows CUI, version `1.31.0+dev.d866d0e2a42f590d979d00b1e7efac9bb5cf0310`; `conpty.dll` and `OpenConsole.exe` present.
- No executable launch, release build, packaging, commit or push was performed; mandatory native Review and release gates remain open.

## ORBIT-FINAL-SPRINT — Resume M02/M03

- Fixed context removal by public ID with ambiguous IDs rejected. Added session file reference controls, preferred routing, transcript scrolling and explicit model availability. Extended CLI history, inspection and cancellation.

- Added schema v4 session reference persistence, model restoration, scoped cancellation and explicit turn dispatch. Corrected queued task payload attribution, rejected noncanonical provider destinations and suppressed duplicate stream text events. CLI now recovers from interactive command errors and reuses the current worker for skills and MCP.

## 2026-12-20 — Final integration
- Scoped Windows runtime ownership by SQLite file identity, moved IDE startup errors to the fallible panel loader, added session selection and streaming to CLI, and connected explicitly scoped Review approvals. Preserve layout in redacted content and check original revisions before Undo.


## 2026-12-26 — Final integration
- Keep review reversals in history as accepted user actions. Validate provider registrations before starting workers. Require approval for isolated in-memory MCP calls and persist outcomes without payloads. Match panel focus to the visible conversation.

## 2026-12-26 — Orbit product identity correction

- Clamped restored native window bounds to the monitor work area while preserving explicit fullscreen behavior.
- Removed visible upstream account, hosted-AI, edit-prediction and help surfaces from the Orbit shell where local-first policy disables them. Verified the current debug executable with the disposable Review workspace and provider management view.
- Visual acceptance remains on hold pending owner approval for the next native Orbit workspace-shell tasks. No release, commit or push.

## 2026-12-26 - Visual-first native preview

- Captured disposable native baseline screenshots for the current shell and management surfaces under `artifacts/visual-qa/native-2026-12-26`.
- Added a scoped Orbit Agent Workspace header, real mode controls, compact model selection, removable context chips and an elevated composer surface using the existing runtime and editor components.
- Current agent_ui regression passed `618/618`, debug build and targeted Clippy passed. After screenshots were blocked because the Computer Use session was stopped by physical Escape. Visual acceptance remains pending and release stays HOLD.

## 2026-12-26 - Orbit Control Center deterministic integration

- Added a loopback-only Control Center server backed by the shared Orbit runtime read model. It uses one-time native login, HttpOnly SameSite session, CSRF validation, exact Host/Origin checks, bounded requests and restrictive security headers.
- Added the native Control Center browser entry point and a responsive local dashboard for provider/model state, search, verified-free filtering, routing, observatory, Skills/MCP and security status. Unsupported provider actions remain disabled until explicit credential and discovery authorization exists.
- Verification: Orbit Agent `78/78`, Control Center security subset `3/3`, fmt, check, Clippy and diff-check PASS. Debug artifact rebuilt successfully. Browser screenshots and live provider inference remain unverified, so release remains HOLD.

## 2026-12-26 - Free Claude Code reference correction

- Corrected the reference from the local Claude Code CLI to the public repository `https://github.com/alishahryar1/free-claude-code`, verified at main commit `af6c37014a7f330319cfb4281b352e55a1ac0bfb`.
- Read-only source review confirmed a Python/FastAPI local proxy and Admin UI with provider/model configuration, discovery, routing/fallback, API transformations and streaming. The repository declares `AGPL-3.0-only`; no source, assets or dependencies were copied into Orbit.
- Orbit's existing Rust/GPUI Control Center and durable runtime remain valid as an independent local-first implementation. The corrected comparison does not change the current implementation; live provider authorization, native/browser verification and visual acceptance remain open gates.

## 2026-12-26 - ORBIT-CLEANUP-001 source and build hygiene

- Audited Orbit source references, Cargo metadata, direct dependencies, feature/platform boundaries, TODO/FIXME markers, debug output and current artifacts without deleting unverified data.
- No proven dead code, unreachable path, duplicate runtime registration or unused direct dependency was found. Zed/GPUI foundation, native target directories, Cargo caches, prototype reference and visual-QA evidence were preserved.
- Inventory recorded 9 visual-QA PNGs (827,673 bytes), 29 prototype files (598,175 bytes), and 22 overlapping live/archive report names requiring owner approval before any consolidation.
- Verification passed: targeted Orbit Clippy `-D warnings`, workspace format check and `git diff --check`. No performance change was made because no measured cleanup bottleneck was established.

## 2026-12-27 — Hướng dẫn cộng tác trên GitHub

- Thêm [README tiếng Anh](../README.md), [README tiếng Việt](../README.vi.md), [hướng dẫn đóng góp](../CONTRIBUTING.md), [quy trình bảo mật](../SECURITY.md) và mẫu issue, pull request.
- Đưa bản sao nguyên văn giấy phép GPL vào thư mục gốc theo DEC-018. Giữ nguyên các giấy phép thành phần.
- Dùng chung [lệnh kiểm tra phần lõi](../scripts/check-core.ps1) giữa máy phát triển và GitHub Actions. Tách kiểm thử giao diện, lưu phiên và provider thật khỏi phạm vi CI này.
