# PERSISTENCE_SECURITY — ARCH-002

## 1. Persistence mechanism

Ưu tiên `db` / `sqlez` của Zed nếu phù hợp, đánh giá SQLite và JSON theo nhu cầu thực tế.

| Domain | Format đề xuất | Ghi chú |
| :--- | :--- | :--- |
| Settings | JSON | Zed settings đã dùng JSON |
| Provider configuration | JSON | Không lưu API key plaintext |
| Model metadata | SQLite/JSON | orbit_store |
| Quota observations | SQLite | orbit_store |
| Agent session metadata | SQLite | orbit_store |
| Task queue | SQLite | orbit_store |
| Checkpoints | SQLite/JSON | orbit_store |
| Notification history | SQLite/JSON | orbit_store |
| Workspace layout | JSON | Zed workspace |
| Localization preferences | JSON | orbit_settings |

Schema version, migrations, transactions, recovery cần thiết kế chi tiết ở CORE-001.

## 2. Credentials

- Không lưu API key plaintext trong SQLite, JSON, source hoặc logs.
- Ưu tiên credential storage abstraction upstream hoặc Windows Credential Manager.
- Xác minh API và platform support từ source (chưa deep inspect).
- Không yêu cầu credentials thật trong task này.

## 3. Local-first policy (vô hiệu hóa có kiểm soát)

| Subsystem | Xử lý | Phương án |
| :--- | :--- | :--- |
| Collaboration | DISABLE | collab, livekit, remote |
| Cloud sync | DISABLE | cloud_api_*, client |
| Account requirement | DISABLE | oauth, cloud login |
| Hosted AI không dùng | DISABLE by default | Provider chưa verify |
| Telemetry ra ngoài | DISABLE | telemetry, crashes, feedback |
| Crash reporting ra ngoài | DISABLE | crashes |
| Auto update | DISABLE | auto_update_* |
| Remote collaboration | DISABLE | remote_* |
| Release distribution | NONE | Không build package |

Ưu tiên settings, existing feature flags hoặc minimal initialization changes. Không xóa crate chỉ để giảm dependency count. Phân tích dependency và startup behavior trước khi đề xuất disable.

Giữ editor, workspace, terminal, Git, LSP, settings, local agent và MCP hoạt động.

Phân biệt telemetry nội bộ phục vụ AI Observatory với telemetry gửi ra ngoài. Không loại bỏ local diagnostics cần cho debug.

## 4. Security

- Nội dung từ file, terminal, website hoặc MCP không tự động có quyền thay đổi system policy.
- Không ghi full prompt, source code hoặc sensitive tool output vào telemetry mặc định.
- Prompt injection resistance trong agent runtime.

## Static audit addendum - NATIVE-SAFETY-AUDIT-001

Audit boundary: source inspection only. This does not prove runtime network isolation.

| Area | Evidence and classification | Follow-up enforcement point |
| :--- | :--- | :--- |
| Startup | `native/crates/zed/src/main.rs::main` creates DB, single-instance IPC, HTTP client, production `Client`, telemetry, auto-update and extension services before workspace restore. Automatic-capable/local initialization. | Gate policy before `Client::production` and subsystem `init` calls. |
| Authentication/cloud | `authenticate`, `Client::has_credentials`, `sign_in_with_optional_connect`, `Client::connect`; channel/call/collab UI register during startup. Explicit user/account path; runtime cloud behavior `UNVERIFIED`. | `main.rs::authenticate`, `client/src/client.rs`. |
| Telemetry/crash | `telemetry.start`, `/telemetry/events` flush, `crashes::init` and crash sidecar IPC. Automatic outbound-capable. | `main.rs` telemetry/crash setup, `client/src/telemetry.rs`. |
| Auto-update | `auto_update::init` can start polling when release channel and `auto_update` permit; setting default is true. Automatic outbound. | `auto_update/src/auto_update.rs::init`. |
| Extensions/LSP | `ExtensionStore::new` reloads, auto-installs configured extensions and checks updates; language adapters can download LSP binaries or invoke package managers. Automatic-capable/user-project dependent. | `extension_host/src/extension_host.rs`, `languages/src/*`, `node_runtime/src`. |
| Hosted AI/search/remote | Copilot, language-model, web-search and remote project paths receive HTTP/client handles; SSH/dev-container paths are request-driven. Explicit user-triggered unless settings differ; `UNVERIFIED`. | `main.rs` provider registration, `zed/open_listener.rs`. |
| Identity/data/IPC | `paths::APP_NAME = "Zed"`; bundle IDs and `release_channel::app_identifier` are Zed; Windows mutex/named pipe use that identifier; DB/logs derive from `data_dir()`. Isolation gap. | `paths/src/paths.rs`, `release_channel/src/lib.rs`, `zed/Cargo.toml`, `zed/windows_only_instance.rs`. |
| Credentials | `zed_credentials_provider` uses system keychain outside Dev; `ClientSettings::credentials_url` defaults from server URL. Credential namespace not Orbit-isolated; runtime storage `UNVERIFIED`. | `zed_credentials_provider/src/zed_credentials_provider.rs`, `client/src/client.rs`. |

Required local editor, project, terminal, Git and LSP paths should remain enabled. Unknown behavior remains `UNVERIFIED` until HOME_MODE runtime observation is authorized.

## NATIVE-SAFETY-DESIGN-001

### Canonical policy

`orbit_core::LocalFirstPolicy` is the single policy authority. It currently exposes
`account_required() == false`, `auto_update_enabled() == false` and the zero-cost
lock default. Do not add independent constants in `zed`, `client` or UI crates.
Extend this policy with named decisions for automatic outbound traffic, automatic
downloads, cloud/collaboration, hosted AI/search and remote restore, then make the
native shell depend on `orbit_core`. The shell may adapt these decisions to
existing settings, but must not redefine their defaults.

### Identity, storage, credentials and IPC

| Boundary | Minimal design | Source points |
| :--- | :--- | :--- |
| Binary/app identity | Keep internal Cargo package `zed`; rename only the executable, application identity and required namespaces to Orbit. Keep the compile-time name/path assertion and add bundle/channel assertions. | `zed/Cargo.toml`, `zed/src/main.rs`, `release_channel/src/lib.rs` |
| Windows paths | Make `paths::APP_NAME` and lowercase form derive from `orbit_core::APP_NAME`; preserve config, data, logs, DB, extensions and language-server subdirectories. | `paths/src/paths.rs` (`config_dir`, `data_dir`, `logs_dir`, `database_dir`, `extensions_dir`, `languages_dir`) |
| Custom profile | Keep `--user-data-dir`, but reject known Zed default/profile paths and derive all Orbit subpaths from the validated custom root. Do not migrate or read Zed data implicitly. | `paths::set_custom_data_dir`, `zed/src/main.rs`, `cli/src/main.rs` |
| Credentials | Namespace keychain entries with Orbit identity + release channel + server URL. Compute this in one helper used by `ClientCredentialsProvider::credentials_url`; no Zed fallback or migration. | `client/src/client.rs`, `zed_credentials_provider/src/zed_credentials_provider.rs` |
| Single instance/IPC | Use an Orbit/channel/profile namespace for the mutex, named pipe and CLI handshake. Share the namespace helper between native and CLI; do not reuse Zed names. | `release_channel/src/lib.rs`, `zed/src/zed/windows_only_instance.rs`, `cli/src/main.rs` |
| Bundles/URLs | Change bundle identifiers, display names and URL schemes together; preserve local file/CLI opening under an Orbit scheme. | `zed/Cargo.toml`, `release_channel/src/lib.rs`, `zed/src/main.rs`, `zed/src/zed.rs` |

### Startup policy and outbound classification

| Subsystem | Startup rule | Explicit operation that remains allowed |
| :--- | :--- | :--- |
| Account/auth | Do not run background `authenticate` when `account_required()` is false; keep the existing SignIn action. | User-initiated sign-in/sign-out. |
| Cloud/collaboration | Do not connect or restore cloud/collab state automatically. Gate `Client::connect`, channel join and call setup. | User opens/joins a channel or starts collaboration. |
| Telemetry/crash | Keep local event queue/log and local diagnostics; block remote flush/upload by default. Gate `telemetry.flush_events_inner` and crash uploader setup separately. | Owner-approved diagnostics submission. |
| Auto-update | `auto_update::init` must not start polling when `auto_update_enabled()` is false. | User invokes Check for Updates. |
| Hosted AI/search | Provider registration may be inert; every request must carry explicit user/agent authorization and pass the policy gate. | User submits an AI/search request. |
| Extensions/LSP | Skip `auto_install_extensions` and `check_for_updates`; set `NodeBinaryOptions::allow_binary_download` false and prevent implicit LSP downloads. | User installs/updates an extension or language server. |
| Remote development | Disabled for Orbit v1, including automatic restore and explicit upstream remote flows. Gate `open_remote_project` and dev-container/SSH requests behind a future approved capability. | None in Orbit v1. |

### Central bypass control and implementation sequence

The shared `ReqwestClient`/`HttpClientWithUrl` is installed at `main.rs` and reused
through `Client::http_client()` by telemetry, auto-update, extensions, NodeRuntime,
Copilot, web search and agent registries. Subsystem guards alone can miss indirect
`send` calls. Add one policy-aware wrapper at `http_client::HttpClient::send` with
an explicit outbound-intent token for allowed user operations; keep local
filesystem, process, Git and installed LSP paths outside this gate.

Implementation order: (1) Orbit identity/path/credential/IPC namespace; (2) add
`orbit_core` to the native shell and extend the canonical policy; (3) add the
central HTTP gate; (4) gate startup initializers and background tasks; (5) mark
explicit actions with authorization; (6) run HOME_MODE regression tests.

### Required HOME_MODE acceptance tests

- Pristine first launch creates only Orbit config/data/log/db/extension/language-server paths; existing Zed paths and credentials are not read or changed.
- Orbit and Zed, and separate Orbit channels/profiles, do not share Windows mutexes, named pipes, bundle IDs or CLI IPC.
- Cold start records zero outbound requests, zero automatic downloads, no account prompt and no cloud/remote connection.
- Explicit sign-in, update check, AI/search, extension/LSP install and remote open each produce only their authorized request; denied intents fail locally without a request.
- Existing local editor, project restore, terminal, Git, installed extensions and installed language servers work offline.
- Restart restores local workspace/session state only; malformed/missing policy or credential data fails closed without importing Zed state.

## NATIVE-SAFETY-DESIGN-001-FIX

This revision supersedes conflicting statements above and remains a design-only
artifact. It does not prove runtime isolation or authorize implementation yet.

### Orbit v1 capability baseline

- Keep Cargo package identity `zed` for upstream dependency compatibility. The
  executable, bundle identifiers, URL schemes, Windows mutex/named-pipe names,
  profile roots and credential keys must use an Orbit-specific namespace.
- Disable upstream account, cloud sync, collaboration, remote development,
  hosted AI/search, telemetry upload, crash upload and auto-update for Orbit v1.
  Preserve local diagnostics, local telemetry queues/logs and local crash data
  only; no upload or cloud fallback is permitted.
- Preserve local editor/project/terminal/Git, diagnostics, installed extensions
  and installed language servers. Existing local binaries must be used without
  implicit download or package-manager invocation.

### Authorization and defense in depth

Explicit user authorization is necessary but not sufficient. A network operation
also requires: (1) Orbit v1 feature allowlist, (2) applicable provider and cost
policy, (3) approved destination/operation, and (4) a scoped authorization that
is one-shot, expires, records the originating action and cannot be inherited by
unrelated background tasks. Authorization must not be stored in a global mutable
flag or copied into detached tasks without an operation-bound token.

The shared `http_client::HttpClient::send` gate is only one layer. The design
must separately account for WebSocket/client connection setup, SSH and remote
transport, subprocesses and package managers, Git remote operations, extension
and LSP downloads, dev containers, and MCP servers/tools. Each boundary needs a
deny-by-default adapter or explicit audited handoff; a passing HTTP-gate test is
not network-isolation evidence.

### Policy ownership and crate direction

`orbit_core::LocalFirstPolicy` remains the only source of local-first defaults.
Extend it once for the v1 capability decisions and let the native shell adapt
those decisions. Keep `orbit_core` independent of `zed`, `http_client` and UI
crates. If `http_client` needs a gate, define a small generic authorization
trait/token there and let the `zed` integration provide the Orbit policy; do not
create an `http_client -> orbit_core -> zed` cycle or duplicate defaults.

### Windows isolation requirements

All profile roots must be absolute, normalized and validated before use. Reject
known Zed roots, path traversal, normalization aliases, reparse-point/junction
and symlink escapes, and namespace collisions between channels/profiles. Apply
the same validated namespace to config, data, logs, DB, extensions, language
servers, credentials, mutexes, named pipes and CLI handshakes. Never migrate,
read or fall back to Zed credentials/data.

### Implementation and verification gates

Preserve the pinned baseline build and verify its source/lock/toolchain identity
before any native implementation. Then implement in this order: identity and
path validation; credential/IPC namespace; canonical policy wiring; startup
disable gates; boundary adapters; explicit operation tokens; regression tests.

HOME_MODE must use synthetic credentials and local mock endpoints/fake HTTP
clients where possible. Required tests cover pristine first launch, unchanged
Zed profile, reparse-point/path collision rejection, isolated IPC/credentials,
zero cold-start outbound/download activity, disabled v1 capabilities, denied
authorization inheritance, and offline local editor/project/terminal/Git/
diagnostics/installed-extension/LSP behavior. No real provider call is required.

## 5. Unverified assumptions

- db/sqlez API chi tiết chưa inspect từ source local.
- Windows Credential Manager API chưa verify từ source.
## STORE-DESIGN-001 — Durable persistence and crash recovery

This section is the authoritative design addendum for `orbit_store`. It defines
boundaries only; it does not implement storage, serialization, migrations or
filesystem operations.

### Ownership and adapter choice

`orbit_store` owns durable task/session/checkpoint state, tool journal state,
quota observations and reservations, model performance samples and context
references. `orbit_tasks`, `orbit_agent` and `orbit_models` remain domain owners;
the store persists validated records and does not decide routing, permissions or
tool execution. Credentials are owned by the credential provider, never by
`orbit_store`.

Local source evidence supports reusing `db`/`sqlez` through a thin adapter:
`db::AppDatabase` opens a scoped SQLite file, enables WAL/busy timeout and runs
inventory-registered migrations; `sqlez::Connection::with_savepoint` provides
rollback boundaries; `ThreadSafeConnection::write` serializes writes; migration
text and order are checked and run under a savepoint. No local `orbit_store`
crate or Orbit-specific schema API exists yet. JSON remains appropriate only for
human-editable settings/export, not execution state. The adapter must fail closed
if the scoped database cannot be opened; upstream fallback in-memory behavior is
not acceptable for durable execution state.

### Stable identities and minimal schema

Every row carries `schema_version`, `created_at_ms`, `updated_at_ms` and a stable
domain identity. IDs reuse existing types: `TaskId`, `ExecutionAttemptId`,
`SessionRef`, `CheckpointId`, `ActionId`, model/request/attempt IDs and provider
model keys. Composite uniqueness is required for `(task_id, attempt_id,
sequence)`, `(task_id, action_id)`, reservation attempt identity and context
reference revision.

| Record | Required durable fields | Limits and invariants |
| :--- | :--- | :--- |
| Task | task/project identity, title/instructions, queue order, state, dependencies, active attempt, cancellation/reconciliation state | one active task globally; bounded instructions/dependencies/attempt history |
| Session | session identity, task identity, lifecycle, model request identity, timestamps | task ownership immutable; no cross-task restore |
| Checkpoint | checkpoint/task/attempt/session IDs, sequence, progress, pending/completed actions, relevant file refs, context budget, recovery safety | monotonic sequence; validate before insert; immutable revisions |
| Tool journal | action/task/attempt IDs, effect, status, sequence, partial-side-effect flag | durable intent before side effect; no automatic replay of `Started`/`OutcomeUnknown` |
| Quota observation | scope/window, limits/remaining, reset, observed time, freshness/state/provenance | stale/unknown is not eligible; bounded by scope/window |
| Quota reservation | request/attempt/model IDs, state, timestamps, reconciliation evidence | `OutcomeUnknown` retained until explicit safe reconciliation |
| Model performance | model key, timing/token sample, source/freshness, observed time | bounded per-model and global retention; estimates cannot replace verified samples |
| Context reference | task/session, item/source/revision, trust/provenance, size/token metadata | no raw secret/prompt by default; stale revisions invalidated |

### Versioning, transactions and intent ordering

Use one store schema version and ordered, immutable migration steps. A migration
must be idempotent, checked against stored migration text/version, run inside a
savepoint, and reject incompatible newer versions. Unknown columns/versions,
failed foreign-key checks or malformed identity rows cause fail-closed recovery;
they must not be silently discarded.

The atomic boundary for starting work is: validate task ownership and single
active-task state; persist task/attempt/session transition; persist checkpoint
and tool `Planned` intent; persist quota reservation; commit; only then dispatch
provider/tool side effects. Side-effect completion transitions and usage/effect
evidence are separate atomic writes. A rollback leaves no dispatchable intent.

### Restart and corruption recovery

On restart, load and validate schema, identities, monotonic sequences, task
state, journal and reservations before enabling dispatch. Restore at most one
active task; all other runnable tasks remain queued. `Started` or
`OutcomeUnknown` tool actions become reconciliation-required and are never
replayed automatically. Requests with incomplete lifecycle become unknown and
must be reconciled with provider evidence before retry. Reservations in
`Reserved` or `OutcomeUnknown` remain durable and block unsafe reuse until a
fresh quota/reconciliation decision releases them. Active tool approvals are
invalidated on restart; callers must obtain new operation-bound approvals.

Corruption handling is fail-closed: preserve the original database read-only or
in a separately named recovery copy, record only non-sensitive failure metadata,
disable dispatch and require operator-directed repair. Do not overwrite the
source database, import another profile, or fall back to a new empty durable
store while claiming recovery.

### Retention, payload and credential isolation

Apply bounded row counts and byte limits per task, session, journal, checkpoint,
reservation, observation, performance and context-reference category, plus a
global store limit. Archive only terminal, reconciled records using a versioned
envelope and integrity marker; never archive unresolved actions or reservations.
Delete/compact only after retention policy, active references and recovery
watermarks permit it. Store hashes, IDs, summaries and bounded excerpts rather
than raw prompts, source files, tool payloads, secrets or credentials.

Credential material remains in an Orbit/channel/profile-scoped credential
provider namespace. The store may persist provider/model identifiers and a
non-secret credential reference, never API keys, refresh tokens, cookies or
authorization headers; no Zed fallback, migration or cross-profile lookup is
allowed.

### HOME_MODE acceptance tests

- Round-trip persists and restores tasks, sessions, checkpoints, journal entries,
  quota records, performance samples and context references with stable IDs.
- A failed multi-record transaction rolls back every record and creates no
  dispatchable intent; interrupted writes recover through WAL/migration checks.
- Restart marks started/unknown tool actions and incomplete requests for
  reconciliation, with no automatic side-effect replay.
- Reserved and unknown quota reservations survive restart and are released only
  by safe reconciliation; stale/duplicate identities are rejected.
- Schema migration accepts ordered compatible steps, rejects incompatible/newer
  versions and leaves the source recoverable.
- Corrupted/truncated storage disables dispatch, preserves evidence and does not
  silently create an empty replacement.
- Restart invalidates all active approvals; task/session/attempt mismatches are
  rejected.
- Retention enforces per-category/global limits without deleting unresolved
  safety records; archived data is versioned and bounded.
- Credential isolation proves Orbit/channel/profile separation and absence of
  secrets in rows, logs, archives and recovery metadata.

### Unsupported assumptions and deferred cases

- `db`/`sqlez` APIs are locally inspected only at connection, savepoint,
  migration and write-queue level; exact adapter ergonomics, locking behavior
  under native crash and backup guarantees remain unverified.
- SQLite WAL durability settings, Windows flush semantics, corruption injection,
  credential-provider namespace behavior and actual path validation are
  `DEFERRED_HOME`.
- Deferred implementation/tests include schema, serialization, migration code,
  crash interruption harness, corruption fixtures, retention/archive worker,
  credential adapter, scheduler restore integration and native runtime
  verification.
