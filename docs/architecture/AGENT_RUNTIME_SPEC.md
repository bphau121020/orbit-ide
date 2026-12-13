# AGENT_RUNTIME_SPEC — ARCH-002

## Recovery domain foundation

## REBUILD-004 integration status

`orbit_agent::DomainCoordinator` now coordinates the actual public APIs of `orbit_models` and `orbit_tasks`. Checkpoint and journal identities use the owner task types for task, execution-attempt and session semantics; checkpoint, model-request and tool-action identities remain distinct. Model routing is delegated to `ModelRegistry::route`, while the scheduler remains the sole owner of lifecycle and active-slot release.

Quota/approval signals, cancellation, unknown outcomes and reconciliation are generation-bound by `orbit_tasks`. Retry/failover budget is bounded and consumed only by an accepted transition. The coordinator performs no provider request or tool execution.

`RECOVERY-DOMAIN-001` bổ sung crate `orbit_agent` làm boundary thuần domain cho checkpoint, tool journal, failure classification và recovery decision. Crate không thực thi request/tool, không sở hữu task state và không cung cấp agent runtime.

- Checkpoint phân biệt logical task, execution attempt, model request, session và tool action; metadata chỉ giữ structured progress, file/symbol references và context budget.
- Journal có typed effect/status, identity binding, monotonic sequence và bounded capacity. `OutcomeUnknown` hoặc partial side effect luôn yêu cầu reconciliation trước recovery.
- Recovery decision kiểm tra cancellation, checkpoint safety, journal evidence, Zero Cost Lock, model revalidation và bounded retry/failover budget.
- Context handoff chỉ là structured metadata; không chứa chain-of-thought, credentials hoặc full tool output.
- In-memory checkpoint/journal không được coi là durable sau restart. Future persistence layer phải xác nhận durability trước resume.

The current checkout contains all four reconstructed Orbit crates. Provider runtime, durable persistence, restart resume and native runtime remain outside this source-level verification boundary.

## 1. Mục đích

Tái sử dụng agent runtime của Zed (`agent`, `acp_thread`, `acp_tools`, `agent_servers`, `context_server`). Orbit runtime chạy local, single-user, không collaboration.

## 2. Integration points

| Integration point | Nguồn Zed | Vai trò |
| :--- | :--- | :--- |
| Session lifecycle | `agent`, `acp_thread` | Phiên agent |
| Context collection | `context_server` | Truyền ngữ cảnh cho model |
| Prompt construction | `agent` | Xây dựng prompt |
| File/symbol selection | `language`, `editor` | Chọn file/symbol cho context |
| Tool execution | `acp_tools`, `agent_skills` | Chạy công cụ |
| File editing | `editor`, `multi_buffer` | Sửa buffer |
| Terminal execution | `terminal` | Chạy lệnh qua PTY |
| MCP | `agent_skills` (nếu có) | Kết nối MCP server |
| Skills | `agent_skills` | Kỹ năng agent |
| User approval | GPUI modal / orbit_ui | Xác nhận hành động |
| Cancellation | `language_models` | Hủy yêu cầu stream |
| Checkpoints | `agent` | Lưu điểm khôi phục |

## 3. Token optimization

- Context budget theo model.
- Relevant file selection (không gửi toàn bộ repository).
- Incremental context.
- Tool output truncation.
- Structured task summaries.
- Conversation compaction.
- Prompt caching nếu provider hỗ trợ.
- Không gửi lại tool output không liên quan.
- Không gọi thêm LLM chỉ để tạo UI status.

## 4. Quyền tool execution

- File scope, workspace boundary.
- Sensitive file handling.
- Command approval, destructive action approval.
- MCP trust boundary.
- Prompt injection resistance (nội dung từ file/terminal/website/MCP không tự động có quyền thay đổi system policy).

## 5. Checkpoint

- Chỉ lưu task state, structured summaries, completed actions, pending actions, context cần thiết.
- Không sử dụng chain-of-thought nội bộ làm checkpoint.
- Không lưu API key plaintext.

## 6. Unverified assumptions

- ACP (Agent Client Protocol) chi tiết chưa deep inspect từ source.
- MCP client có sẵn trong Zed chưa xác minh (cần kiểm tra crate `mcp` hoặc qua `agent_skills`).
## UI-007 — AI-first conversation and CLI interface contract

Orbit có hai interface độc lập nhưng dùng chung một Agent Runtime domain boundary:

| Interface | Owns | Must not own |
|---|---|---|
| IDE/GPUI Agent panel | conversation rendering, composer, session navigation, review presentation, focus/localization | provider/tool execution, duplicate task scheduler, permission policy |
| Standalone Agent CLI | terminal input/output, command parsing, session selection, diff/status presentation | alternate runtime, alternate session store, bypass permission or active-task rules |

Shared services are `AgentSessionStore` (persistent messages, checkpoints, context references and bounded history), `ToolPermissionEngine`, `SequentialScheduler` (single active task), `DomainCoordinator`, `ContextAssembler`, `ModelRegistry` and gateway/recovery boundaries. The CLI and IDE submit the same typed task/session/request commands and consume the same bounded read models/events. Interface-origin metadata is observational only and cannot grant permission or bypass task ownership.

Conversation is the primary interaction: user message → assistant response → compact expandable tool activity → follow-up message, with resume/stop/retry and persistent session history. Ask, Agent, Plan and Queue are presentation/execution intents; Agent is the default. Queue is optional orchestration and must not become the required path for direct chat. Change review is a local projection: each simulated execution turn exposes file path, status, additions/deletions, origin (`Agent` or pre-existing user modification), inline diff and scoped undo. Review never implies commit or push; remote state is explicit and disconnected/connected evidence only.

### Proposed standalone CLI commands

| Command | Purpose | Shared runtime operation |
|---|---|---|
| `orbit agent chat [message]` | continuous conversation; follow-up from stdin | create/resume session and append message |
| `orbit agent run [message]` | execute with default Agent mode | create task/attempt and stream bounded events |
| `orbit agent ask [message]` | answer-only intent | no tool side effect unless explicitly allowed |
| `orbit agent plan [message]` | produce/update plan | persist plan summary, no execution by default |
| `orbit agent resume <session>` | continue a session/checkpoint | revalidate revisions, permission and active slot |
| `orbit agent stop <session>` | request cancellation | generation-bound cancellation/reconciliation |
| `orbit agent retry <session>` | explicit new attempt | never replay uncertain side effects |
| `orbit agent sessions [--limit N]` | list bounded session history | session store read model |
| `orbit agent tasks [--state STATE]` | inspect optional orchestration queue | scheduler read model |
| `orbit agent models [--eligible]` | inspect routing candidates | model registry/quota read model |
| `orbit agent diff <session>` | inspect changed-files/review evidence | journal/change review projection |
| `orbit agent status [session]` | inspect task/session/provider state | bounded runtime read model |

CLI output must label synthetic/mock data, tool activity, unknown outcomes and local-only Git state. Neither interface may call a provider/tool directly from the presentation layer. GPUI remains responsible for main-thread rendering/focus; CLI owns terminal formatting; background runtime owns scheduling, context, routing, permission revalidation and recovery.

## AGENT-INTEGRATION-DESIGN-001 — Complete Orbit Agent lifecycle

This addendum is design-only and is authoritative for the Orbit execution
boundary. It composes existing domain APIs; it does not implement a session
runtime, tool adapter, persistence adapter or GPUI integration.

Provider prompt caching and cross-model context reuse are never assumed; every
replacement model receives a newly validated context selection or handoff.

### 1. Lifecycle and identity ownership

`orbit_tasks::TaskQueue` and `SequentialScheduler` own task state, queue order,
dependencies, the single active slot and execution-attempt lifecycle. The agent
runtime owns orchestration state but never duplicates scheduler state.

| Identity | Owner | Lifetime and binding |
| :--- | :--- | :--- |
| `TaskId` | `orbit_tasks::TaskSpec/TaskQueue` | Logical user task; immutable across retries/failover |
| `SessionRef` | task/checkpoint domain | Agent session reference; bound to one task |
| `ExecutionAttemptId` | `SequentialScheduler` | One task attempt; changes on explicit retry |
| logical request / `ModelRequestRef` | checkpoint/persistence boundary | One model request record; distinct from network retries |
| `NetworkAttemptId` | `DomainCoordinator` | One provider dispatch generation; changes on accepted retry/failover |
| `RequestId` / model `AttemptId` | `AiGateway` / `orbit_models` | Provider request and usage identity |
| `ActionId` | journal/tool boundary | One planned tool action; binds task and attempt |
| `EventId` | gateway stream boundary | One stream event; duplicate/stale protection |

No identity may be copied into another task, detached background operation or
replacement attempt without an explicit new binding. These identities remain
distinct even when they represent one user-visible run.

### 2. End-to-end execution order

1. The UI boundary creates a validated `TaskSpec`; the scheduler queues it and
   enforces capacity/dependencies. `start_next` or `start` creates the only
   active `ExecutionAttemptId`; the coordinator creates its binding.
2. The runtime creates a session/checkpoint handoff containing objective,
   constraints, progress, file/symbol references and unresolved issues. It does
   not persist chain-of-thought, credentials or unrestricted tool payloads.
3. The context engine adds typed task/instruction/file/diagnostic/tool/history
   items, preserves mandatory instructions and unresolved outcomes, deduplicates
   by provenance/revision and calls `optimize` with the candidate model budget.
   Required items must fit global budget; optional category allocations may be
   omitted. Replacement models reconstruct the handoff and revalidate revisions.
4. Build `RoutingRequest` from optimized token estimates and capabilities.
   `DomainCoordinator::route` delegates hard filters to `ModelRegistry::route`:
   access/terms, availability, capabilities, context/output limits, fresh quota
   and rate evidence, canonical `LocalFirstPolicy` and deterministic choice.
5. If no model is eligible, retain the active task and enter quota/provider/user
   wait using the scheduler generation-bound signal. Never select a paid, stale,
   unknown or non-revalidated model.
6. Immediately before dispatch, rerun routing/quota checks at `now_ms`, verify
   task/attempt/network binding, capacities and duplicate state. The future
   durable boundary records session, attempt, `Planned` tool intents and quota
   reservation before side effects.
7. `AiGateway` owns provider start, request IDs, stream lifecycle, event
   deduplication and reservation state. Normal start keeps `Reserved`; confirmed
   rejection removes it; transport/unknown outcome becomes `OutcomeUnknown`.
8. Accept chunks and usage only for matching request/attempt/network generation
   and non-terminal lifecycle. Delegate usage to `orbit_models`; record
   performance only from observed timing/token evidence.
9. Convert model tool proposals to typed requests. Immediately before execution,
   revalidate task/attempt/workspace/target, `ToolPermissionEngine`, cancellation,
   unresolved outcomes and LocalFirstPolicy. Approval is scoped, one-shot and
   expiry-bound. Permission is separate from execution.
10. The future tool adapter records journal intent before side effect and uses
    `Planned -> Started -> ConfirmedSuccess/ConfirmedFailure/Cancelled/
    OutcomeUnknown`. Bounded classified output returns through context selection.
11. Completion records final evidence, releases reservation only after confirmed
    terminal outcome, completes the scheduler attempt and clears the binding.

### 3. Waiting, cancellation and reconciliation

- Approval wait uses `begin_approval_wait` and generation-bound `SignalToken`;
  `approve` is followed by fresh permission revalidation.
- Quota wait uses `begin_quota_wait`; `quota_revalidated` requires matching task,
  attempt, generation and fresh routing/quota evidence.
- Cancellation uses `request_cancellation`; the provider is asked to cancel, but
  slot/reservation remain held until matching confirmation or reconciliation.
- `OutcomeUnknown`, `Started` journal actions and partial side effects never
  trigger replay. Recovery requires matching checkpoint/journal evidence.
- `evaluate_recovery` checks cancellation, checkpoint safety, journal evidence,
  routing and bounded retry/failover budget; `accept_transition` revalidates the
  replacement and increments network generation before consuming budget.

### 4. Durable transaction and restart boundary

The persistence adapter must atomically cover: task/session/attempt activation
and checkpoint handoff; routing evidence plus quota reservation; `Planned` tool
intent before side effect; provider lifecycle plus reservation transition; and
terminal outcome, usage, reconciliation evidence and scheduler release.

After restart, validate schema, identities, active attempt, checkpoint, journal
and reservations before dispatch. Restore at most one active task, invalidate
active approvals, mark incomplete provider/tool work unknown or reconciliation-
required, preserve unresolved reservations and never replay uncertain effects.
Corruption or missing durable evidence fails closed.

### 5. Error propagation and bounded ownership

`TaskError` remains scheduler-owned and maps to `DomainError`. Routing returns
structured exclusions/states. Gateway maps provider, stale, duplicate, capacity
and unknown-outcome errors without converting uncertainty to success. Context
returns typed budget/identity/size errors. Tool permission returns typed reasons
and never invokes a tool. Every queue, journal, checkpoint, context, request,
reservation, event, observation and approval store has explicit capacity; active
and unknown safety records are not evicted.

### 6. GPUI and background-worker responsibilities

GPUI/main-thread code owns user intent, visible task/session state, approval UI,
cancellation commands and read models. Background workers own context assembly,
routing, provider streams, journal/persistence transactions and tool adapters.
Workers return typed events to the main thread and never mutate GPUI directly.
The scheduler/coordinator remain synchronous domain APIs; the future runtime
supplies execution and serialization.

### 7. Minimal integration interfaces

- `AgentSessionDriver`: create/restore session, submit task, consume stream/tool
  events, complete/fail/reconcile.
- `ContextProvider`: produce bounded typed items and handoff reconstruction data.
- `ModelRouter`: build/revalidate `RoutingRequest` and return selection/wait/fail.
- `DurableExecutionStore`: atomic task/session/checkpoint/journal/reservation
  transactions and restart read model.
- `ToolExecutor`: receive an already-approved typed request and return bounded
  outcome evidence without belonging to the domain crate.
- `UiEventSink`: deliver progress, approval, quota, cancellation and error events.

Adapt existing `DomainCoordinator`, `ContextAssembler`, `AiGateway`,
`ToolPermissionEngine`, `ToolExecutionJournal` and `SequentialScheduler` behind
these interfaces; do not create competing engines.

### 8. HOME_MODE acceptance scenarios

1. **Successful task without tools:** context fits, fresh zero-cost model routes,
   stream completes, usage persists and the single slot releases.
2. **Approved tool:** durable intent, matching approval, immediate revalidation,
   journal transitions, bounded output and successful completion.
3. **Denied/expired approval:** execution is never invoked; stale/replayed token
   is rejected and task waits for a typed user decision.
4. **Rate limit/failover:** fresh eligible zero-cost replacement routes, context
   reconstructs, reservation reconciles and uncertain effects are not replayed.
5. **No eligible zero-cost model:** quota/provider/user wait or no-compatible
   state; no paid/unknown dispatch.
6. **Mandatory context overflow:** typed insufficient-budget error; no request.
7. **Cancellation:** streaming/tool cancellation holds slot/reservation until
   matching confirmation or reconciliation.
8. **Unknown tool outcome:** journal/reservation remain unresolved; evidence is
   required and automatic replay is rejected.
9. **Crash/restart:** one active task at most is restored, approvals invalidated,
   and uncertain work is reconciled before dispatch.
10. **Duplicate/stale/capacity:** duplicate dispatch/event and full tracking
    capacity fail safely without evicting active or unresolved state.

### 9. Missing APIs and integration blockers

No complete `AgentSessionDriver`, durable store adapter, tool executor, GPUI
event bridge, context-to-provider streaming loop or approval restart generation
exists. `AiGateway` does not invoke `ToolPermissionEngine`; persistence, native
execution boundaries, Windows target validation, terminal/MCP adapters, crash
durability and the full integration test sequence remain `DEFERRED_HOME`.
## UI-008 — Code review and Git boundary

Code review extends the UI-007 change-review projection; it does not create a second diff engine. The projection is grouped by session and conversation turn and carries path, added/modified/deleted/renamed status, line counts, origin, revision and reversible scope. Unified and side-by-side views are presentation modes over the same evidence.

Keep, scoped file undo and turn undo require origin and revision checks. Pre-existing user modifications or conflicting revisions are preserved and block undo. Open-in-editor is a read/navigation request. Stage, unstage and commit controls in the prototype are synthetic interactions; commit requires explicit confirmation and neither interface may imply staging, commit or push without confirmed Git evidence. Working tree, staged set, local history and remote connectivity remain separate read models; disconnected remotes require no login.

The execution log records actual versus simulated test results, warnings, failures and unknown outcomes with provenance. IDE and CLI consume the same bounded review/log read models. Native implementation should adapt Zed Git status/history, diff editor and editor navigation components while keeping Orbit session/turn ownership in the shared runtime.
## UI-009 — Standalone CLI contract

Orbit CLI is a second presentation interface over the existing Agent Runtime, `AgentSessionStore`, `ToolPermissionEngine`, `SequentialScheduler`, gateway, context and change-review read models. It owns terminal parsing/rendering only; it does not own scheduling, permissions, provider/tool execution or a second command specification. Interactive chat and single-command execution both bind to the same session/task/attempt identities and process-wide single-active-task slot.

### Command contracts

`orbit chat [message]` opens/resumes continuous conversation; `orbit agent [message]` executes one Agent-mode request; `orbit plan [message]` persists a non-executing plan; `orbit resume <session>` resumes after revalidation; `orbit sessions [--limit N]` lists bounded history; `orbit models [--eligible]` shows model/quota/TPS/token data and Zero Cost Lock; `orbit diff <session>` shows changed-file review and scoped undo eligibility; `orbit tasks [--state STATE]` reads optional queue state; `orbit status [session]` reads task/session/provider/approval/reconciliation state. Every command supports plain text by default and optional structured JSON, with data on stdout and diagnostics/warnings/errors on stderr.

Interactive slash commands are `/help`, `/model`, `/context`, `/diff`, `/undo`, `/resume`, `/stop` and `/clear`. Streaming responses expose compact tool activity, approval prompts and execution summaries. Restricted actions never become authorized because the CLI is headless: absent explicit valid approval, exit safely with a non-success code and explain the required action. `/undo` preserves pre-existing or conflicting user changes.

Ctrl+C requests generation-bound cancellation and reconciliation; EOF ends input without starting parallel work. Non-interactive exit codes distinguish success, usage/error, denied approval, cancellation and unknown outcome. Output falls back from Unicode/ANSI to plain text, wraps to terminal width, avoids motion by default and never relies on color. IDE/CLI handoff revalidates session revision, active slot, permission and unresolved outcomes; it never transfers authority across tasks.
## UI-010 — Context and agent-control presentation boundary

The Agent workspace may present bounded read models from `ContextAssembler`/`ContextSelection`/`ContextTokenUsage`, `ContextHandoff` and checkpoint/recovery summaries: model window, reserved output, safety margin, category allocation, required versus optional items, revision references, original versus optimized estimates and provider-reported usage as separate fields. Mandatory instructions and unresolved `OutcomeUnknown` summaries are never removable; smaller-model warnings must be explicit. Attachments are references with revision/provenance, not filesystem authority.

Permission controls present `ToolPermissionEngine` `PermissionDecision` (`Allow`, `RequireApproval`, `Deny`), `PermissionReason`, `ApprovalId`/`ApprovalReceipt`, `ToolKind`, task/workspace scope and expiry. Approve-once is single-use and dispatch must revalidate stale, expired, mismatched or replayed approvals. `LocalFirstPolicy` remains authoritative. Cancellation maps to existing `CancellationState`; pending cancellation retains the sequential slot and `OutcomeUnknown` requires reconciliation before retry.
